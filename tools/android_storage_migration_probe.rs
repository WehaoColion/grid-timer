//! Exercise upgrade, interrupted maintenance and physical reclaim in the installed app.
use super::{
    android_word_acceptance, cmd, dump, elements, ensure_emulator_root, history_fixture_sql,
    installed_version, require_stopped_app, swipe, tap, wait_for_workspace_restore, Node, ACTIVITY,
    DATABASE, PACKAGE,
};
use std::{
    fs,
    path::Path,
    thread::sleep,
    time::{Duration, Instant},
};

const HELPER: &str = "/data/local/tmp/tenrate_history_readback";
const ORACLE: &str = "/data/local/tmp/tenrate_migration_reference.sqlite";
const RESERVE: &str = "/data/local/tmp/tenrate_migration_test_reservation";
const RECLAIM: &[&str] = &["回收空闲空间", "Reclaim unused space"];
const CONFIRM: &[&str] = &["开始整理", "Start maintenance"];
const LOW: &[&str] = &[
    "剩余空间不足，未执行数据库重写。",
    "Not enough free space to rewrite the database safely.",
];
const DONE: &[&str] = &["整理完成", "Maintenance complete"];

fn visible(xml: &str) -> impl Iterator<Item = Node> {
    elements(xml)
        .into_iter()
        .filter(|n| n.package == PACKAGE && n.bounds[0] < n.bounds[2] && n.bounds[1] < n.bounds[3])
}

fn exact(xml: &str, labels: &[&str]) -> Option<Node> {
    visible(xml)
        .find(|n| labels.contains(&n.label.as_str()) || labels.contains(&n.description.as_str()))
}

fn start_sweep() -> Result<(), String> {
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    wait_for_workspace_restore()?;
    let start = Instant::now();
    loop {
        if let Some(me) = exact(&dump()?, &["我的", "Me"]) {
            tap(&me)?;
            break;
        }
        if start.elapsed() > Duration::from_secs(25) {
            return Err("Could not open My account tab".into());
        }
    }
    let wm = cmd(&["shell", "wm", "size"])?;
    let (width, height) = wm
        .lines()
        .last()
        .and_then(|l| l.split_whitespace().last())
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some((w.parse::<i32>().ok()?, h.parse::<i32>().ok()?)))
        .filter(|(w, h)| *w > 0 && *h > 0)
        .ok_or("Invalid emulator display size")?;
    let mut adjustments = 0;
    for _ in 0..24 {
        if let Some(button) = exact(&dump()?, RECLAIM) {
            let center = (button.bounds[1] + button.bounds[3]) / 2;
            if center > height / 2 && adjustments < 4 {
                // Leave room for actual stage text and counters below the control.
                let x = (width / 2).to_string();
                let start = (height * 2 / 3).to_string();
                let end = (height * 2 / 3 - (center - height / 3).min(height / 4)).to_string();
                cmd(&["shell", "input", "swipe", &x, &start, &x, &end, "600"])?;
                adjustments += 1;
                continue;
            }
            tap(&button)?;
            tap(&exact(&dump()?, CONFIRM).ok_or("Missing maintenance confirmation")?)?;
            return Ok(());
        }
        swipe()?;
    }
    Err("Storage maintenance command was not visible in My account".into())
}

fn progress(label: &str) -> Option<(u64, u64)> {
    let (checked, converted) = label
        .strip_prefix("已检查 ")
        .and_then(|s| s.strip_suffix(" 条"))
        .and_then(|s| s.split_once(" 条，已转换 "))
        .or_else(|| {
            label
                .strip_prefix("Checked ")?
                .split_once(" records, converted ")
        })?;
    let (checked, converted) = (checked.parse().ok()?, converted.parse().ok()?);
    (converted > 0 && checked >= converted).then_some((checked, converted))
}

fn stopped() -> Result<(), String> {
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    require_stopped_app()
}

// Compare only the isolated AVD fixture's hashes and byte counts. Keep
// attachment names, user text and live databases out of the artifacts.
fn media_inventory(root: &Path, phase: &str) -> Result<(), String> {
    let app_root = DATABASE.strip_suffix("/databases/app_state.db").ok_or("Unexpected database path")?;
    let script = format!(
        "cd {app_root}/files/note_media/guest && for f in note_*; do test -f \"$f\" || continue; wc -c < \"$f\"; sha256sum < \"$f\"; done"
    );
    let inventory = cmd(&["shell", &script])?;
    receipt(root, &format!("media_{phase}.txt"), &inventory)?;
    println!("Migration {phase}: {} retained guest files", inventory.lines().count() / 2);
    Ok(())
}

fn receipt(root: &Path, name: &str, data: &str) -> Result<(), String> {
    fs::write(root.join(name), data).map_err(|e| e.to_string())
}

fn fingerprint() -> Result<String, String> {
    let result = cmd(&["shell", "sha256sum", ORACLE])?;
    result
        .split_whitespace()
        .next()
        .filter(|v| v.len() == 64 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
        .ok_or("Missing complete SHA256 of independent oracle".into())
}

fn verify(root: &Path, phase: &str, expected: &str) -> Result<(), String> {
    require_stopped_app()?;
    if fingerprint()? != expected {
        return Err("Migration oracle changed before readback".into());
    }
    let result = cmd(&[
        "shell",
        HELPER,
        "--verify-migration",
        DATABASE,
        ORACLE,
        phase,
    ])?;
    require_stopped_app()?;
    if fingerprint()? != expected {
        return Err("Migration oracle changed during readback".into());
    }
    println!("{result}");
    receipt(root, &format!("verified_{phase}.txt"), &result)
}

fn observe_then_stop(root: &Path) -> Result<(), String> {
    let start = Instant::now();
    let mut first = None;
    while start.elapsed() < Duration::from_secs(600) {
        let xml = dump()?;
        for node in visible(&xml) {
            if let Some(counts) = progress(&node.label).or_else(|| progress(&node.description)) {
                match first {
                    None => {
                        receipt(root, "progress_first.xml", &xml)?;
                        first = Some(counts);
                    }
                    Some((checked, rewritten)) if counts.0 > checked && counts.1 > rewritten => {
                        stopped()?;
                        receipt(root, "progress_interrupted.xml", &xml)?;
                        println!(
                            "Observed maintenance progress from {checked}/{rewritten} to {}/{}",
                            counts.0, counts.1
                        );
                        return Ok(());
                    }
                    _ => (),
                }
            }
        }
        sleep(Duration::from_millis(300));
    }
    Err("No two advancing actual history-conversion counts in the installed UI".into())
}

fn terminal(root: &Path, stage: &str, expected: &[&str]) -> Result<(), String> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(2 * 3600) {
        let xml = dump()?;
        if exact(&xml, expected).is_some() {
            return receipt(root, &format!("ui_{stage}.xml"), &xml);
        }
        if exact(
            &xml,
            &[
                "整理未完成，请查看诊断日志。",
                "Maintenance did not complete. Check diagnostics.",
                "整理完成，未回收物理空间。有效历史快照不属于空闲页。",
                "Complete, no physical space reclaimed. Retained history is not free space.",
                "数据库正在保存，请稍后重试。",
                "Database is busy saving. Try again later.",
                "当前处于恢复或写入保护状态，暂不能整理。",
                "Maintenance is blocked by recovery or write protection.",
            ],
        )
        .is_some()
            || exact(&xml, LOW).is_some()
            || exact(&xml, DONE).is_some()
        {
            receipt(root, &format!("unexpected_{stage}.xml"), &xml)?;
            return Err(format!("Unexpected maintenance result at {stage}"));
        }
        sleep(Duration::from_secs(2));
    }
    Err(format!("No physical storage maintenance result at {stage}"))
}

fn available() -> Result<u64, String> {
    let df = cmd(&["shell", "df", "-k", "/data"])?;
    df.lines()
        .last()
        .and_then(|l| l.split_whitespace().nth(3))
        .and_then(|n| n.parse::<u64>().ok())
        .and_then(|n| n.checked_mul(1024))
        .ok_or_else(|| format!("Invalid /data capacity: {df}"))
}

fn under_low_space(root: &Path, hash: &str) -> Result<(), String> {
    // This private reservation is restricted to the dedicated, verified Actions AVD.
    // Leave ample working space for one bounded history transaction and checkpoints.
    let free = available()?;
    let kept = 1536 * 1024 * 1024;
    let size = free
        .checked_sub(kept)
        .filter(|s| *s > 0)
        .ok_or("Not enough initial free space for controlled low-space test")?;
    cmd(&[
        "shell",
        HELPER,
        "--reserve-migration-space",
        &size.to_string(),
    ])?;
    let result = (|| {
        let free = available()?;
        if !(1024 * 1024 * 1024..=kept + 64 * 1024 * 1024).contains(&free) {
            return Err(format!("Invalid measured low-space condition: {free}"));
        }
        receipt(
            root,
            "reserved_space.txt",
            &format!("available_bytes={free}\nreserved_bytes={size}\n"),
        )?;
        start_sweep()?;
        terminal(root, "low_space", LOW)?;
        stopped()?;
        verify(root, "low-space", hash)
    })();
    let cleanup = cmd(&["shell", "rm", RESERVE]);
    result?;
    cleanup.map(|_| ())
}

pub(super) fn run(root: &Path) -> Result<String, String> {
    if cmd(&["shell", "getprop", "ro.kernel.qemu"])?.trim() != "1"
        && cmd(&["shell", "getprop", "ro.boot.qemu"])?.trim() != "1"
    {
        return Err("Dedicated emulator required".into());
    }
    let api = cmd(&["shell", "getprop", "ro.build.version.sdk"])?;
    if !matches!(api.trim(), "35" | "36") {
        return Err(format!("Unexpected Android API: {api}"));
    }
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    ensure_emulator_root()?;
    cmd(&[
        "shell",
        &format!("test ! -e {RESERVE} && test ! -e {ORACLE}"),
    ])?;
    let original = android_word_acceptance::prepare_migration_page(root)?;
    media_inventory(root, "published")?;
    stopped()?;
    media_inventory(root, "stopped")?;
    cmd(&["shell",&format!("sqlite3 -batch -bail {DATABASE} 'PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode=DELETE;'")])?;
    let sql = history_fixture_sql::EMPTY_CHUNK_FIXTURE_TO_V5.replace('\'', "'\"'\"'");
    cmd(&["shell", &format!("sqlite3 -batch -bail {DATABASE} '{sql}'")])?;
    require_stopped_app()?;
    // FULL auto-vacuum can free pages during conversion, bypassing the
    // low-space VACUUM barrier. Keep pages on the tiny stopped emulator
    // fixture only, before seeding history. Leave app policy unchanged.
    let layout = cmd(&["shell", &format!("sqlite3 -batch -bail {DATABASE} 'PRAGMA auto_vacuum; PRAGMA auto_vacuum=NONE; VACUUM; PRAGMA auto_vacuum; PRAGMA quick_check;'")])?;
    let fields: Vec<_> = layout.split_whitespace().collect();
    if !matches!(fields.as_slice(), ["0" | "1" | "2", "0", "ok"]) {
        return Err(format!("Legacy fixture must retain unused pages for explicit reclaim: {layout}"));
    }
    receipt(root, "fixture_layout.txt", &layout)?;
    println!("Migration fixture auto_vacuum before={} after=0 quick_check=ok", fields[0]);
    require_stopped_app()?;
    println!(
        "{}",
        cmd(&[
            "shell",
            HELPER,
            "--seed-migration",
            DATABASE,
            ORACLE,
            &original
        ])?
    );
    let hash = fingerprint()?;
    receipt(root, "reference.sha256", &hash)?;
    verify(root, "initial", &hash)?;
    start_sweep()?;
    observe_then_stop(root)?;
    verify(root, "interrupted", &hash)?;
    under_low_space(root, &hash)?;
    start_sweep()?;
    terminal(root, "reclaimed", DONE)?;
    stopped()?;
    verify(root, "complete", &hash)?;
    android_word_acceptance::reopen_migration_page(root)?;
    Ok(format!("API {} {version}: signed app reclaimed the multi-GiB legacy store after interruption and low space. All history and both private Word attachment generations verified independently.",api.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maintenance_progress_requires_two_real_counts() {
        assert_eq!(progress("已检查 74 条，已转换 70 条"), Some((74, 70)));
        assert_eq!(progress("Checked 16 records, converted 15"), Some((16, 15)));
        for label in [
            "已检查 74 条，已转换 90 条",
            "Checked 5 records, converted 0",
            "prefix Checked 15 records, converted 3",
            "Maintenance complete",
        ] {
            assert!(progress(label).is_none());
        }
    }
}
