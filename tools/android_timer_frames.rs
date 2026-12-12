//! Sample the signed app without a recorder first. Keep the video independent of gfxinfo.
use super::{capture, cmd, find_node, nodes, PACKAGE};
use std::{fs, path::Path, thread::sleep, time::Duration};

fn reading(xml: &str, action: &str) -> Result<(u32, [i32; 4]), String> {
    let control = find_node(xml, action).ok_or_else(|| format!("Missing {action}"))?;
    for node in nodes(xml) {
        let mut parts = node.text.split(':');
        let mut field = || {
            let digits = parts.next()?;
            (digits.len() == 2).then(|| digits.parse::<u32>().ok()).flatten()
        };
        if let (Some(h), Some(m), Some(s)) = (field(), field(), field()) {
            if parts.next().is_none() && m < 60 && s < 60 && node.bounds[3] <= control.bounds[1] {
                return Ok((h * 3600 + m * 60 + s, control.bounds));
            }
        }
    }
    Err(format!("No visible elapsed time above {action}"))
}

fn metrics(root: &Path, name: &str) -> Result<u32, String> {
    let raw = cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "framestats"])?;
    fs::write(root.join(format!("{name}_frames.txt")), &raw).map_err(|e| e.to_string())?;
    let metric = |prefix: &str| raw.lines().find_map(|line| {
        line.trim().strip_prefix(prefix)?.trim().split(|c: char| !c.is_ascii_digit()).next()?.parse::<u32>().ok()
    }).ok_or_else(|| format!("Missing gfxinfo {prefix}"));
    let frames = metric("Total frames rendered:")?;
    let janky = metric("Janky frames:")?;
    let p90 = metric("90th percentile:")?;
    println!("{name}: rendered={frames}, janky={janky}, p90={p90}ms");
    Ok(frames)
}

pub fn running(root: &Path, started: &str) -> Result<(), String> {
    let (before, button) = reading(started, "focus_timer_pause")?;
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    sleep(Duration::from_secs(10));
    let frames = metrics(root, "timer_live")?;
    let ticked = capture(root, "03_timer_ticked")?;
    let (after, current) = reading(&ticked, "focus_timer_pause")?;
    println!("Running: {before}s -> {after}s, pause control {button:?} -> {current:?}");
    if after < before + 9 || current != button || frames < 5 {
        return Err("Timer stopped advancing or the pause target shifted during stationary ticks".into());
    }
    cmd(&["shell", "screenrecord", "--time-limit", "7", "--bit-rate", "6000000",
        "/sdcard/tenrate_timer_live.mp4"])?;
    cmd(&["pull", "/sdcard/tenrate_timer_live.mp4", &root.join("timer_live.mp4").to_string_lossy()])?;
    Ok(())
}

pub fn paused(root: &Path, paused: &str) -> Result<(), String> {
    let before = reading(paused, "focus_timer_resume")?;
    sleep(Duration::from_secs(3));
    let after = reading(&capture(root, "07_timer_still_paused")?, "focus_timer_resume")?;
    println!("Paused: {}s -> {}s", before.0, after.0);
    if before != after { return Err("Paused time or resume target changed".into()); }
    Ok(())
}

pub fn scroll(root: &Path) -> Result<(), String> {
    let first = capture(root, "14_before_scroll")?;
    let (before, _) = reading(&first, "focus_timer_pause")?;
    let bounds = nodes(&first).into_iter().map(|n| n.bounds)
        .max_by_key(|b| (b[2] - b[0]) * (b[3] - b[1])).ok_or("Missing app window")?;
    let x = ((bounds[0] + bounds[2]) / 2).to_string();
    let y = |pct: i32| (bounds[1] + (bounds[3] - bounds[1]) * pct / 100).to_string();
    let (top, bottom) = (y(18), y(78));
    let swipe = |from: &str, to: &str| -> Result<(), String> {
        cmd(&["shell", "input", "swipe", &x, from, &x, to, "440"])?;
        sleep(Duration::from_millis(950));
        Ok(())
    };
    cmd(&["shell", "dumpsys", "gfxinfo", PACKAGE, "reset"])?;
    for _ in 0..2 { swipe(&bottom, &top)?; }
    let grid = capture(root, "15_scrolled_grid")?;
    if find_node(&grid, "focus_timer_pause").is_some() {
        return Err("The timer grid never scrolled past the focus controls".into());
    }
    for _ in 0..3 { swipe(&top, &bottom)?; }
    metrics(root, "timer_scroll")?;
    let restored = capture(root, "16_after_scroll")?;
    let (after, _) = reading(&restored, "focus_timer_pause")?;
    if after <= before { return Err("Work timer stalled across grid scroll".into()); }
    println!("Work timer across grid scroll: {before}s -> {after}s");
    Ok(())
}
