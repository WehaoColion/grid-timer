//! Signed Android API 35 acceptance for work/game timer mode selection and reminders.
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    thread::sleep,
    time::{Duration, Instant},
};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
mod android_fresh_hierarchy;
mod android_launcher_overlay;
mod android_timer_frames;
use android_release_identity::{installed_version, ANDROID_APP_VERSION as VERSION};
const MODE_WORK_ID: &str = "game_timer_mode_work";
const MODE_GAME_ID: &str = "game_timer_mode_game";
const GAME_ACTION: &str = "com.ofairyo.gridtimer.action.GAME_TIMER_REMINDER";

#[derive(Clone, Debug)]
struct Node {
    text: String,
    description: String,
    resource_id: String,
    selected: bool,
    bounds: [i32; 4],
}

fn adb(args: &[&str]) -> Result<Output, String> {
    Command::new("adb").args(args).output().map_err(|error| error.to_string())
}

fn cmd(args: &[&str]) -> Result<String, String> {
    let output = adb(args)?;
    if !output.status.success() {
        return Err(format!("adb {args:?}: {}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn attr(xml: &str, name: &str) -> String {
    let marker = format!("{name}=\"");
    xml.find(&marker).and_then(|index| {
        let tail = &xml[index + marker.len()..];
        tail.find('"').map(|end| tail[..end].to_owned())
    }).unwrap_or_default()
}

fn nodes(xml: &str) -> Vec<Node> {
    xml.match_indices("<node ").filter_map(|(start, _)| {
        let (head, body) = xml[start..].split_once('>')?;
        let raw = attr(head, "bounds");
        let numbers: Vec<i32> = raw
            .split(|ch: char| !ch.is_ascii_digit() && ch != '-')
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse().ok())
            .collect();
        if numbers.len() != 4 || numbers[2] <= numbers[0] || numbers[3] <= numbers[1]
            || attr(head, "package") != PACKAGE || attr(head, "enabled") != "true" {
            return None;
        }
        let resource_id = attr(head, "resource-id");
        let mut description = attr(head, "content-desc");
        if matches!(resource_id.rsplit('/').next(), Some(MODE_WORK_ID | MODE_GAME_ID)) {
            if attr(head, "checkable") != "true" { return None; }
            // Compose can expose the radio state on the tagged parent and
            // its accessible name on a same-bounds immediate child. Never
            // look past this subtree or take a name from the adjacent mode.
            if description.is_empty() && !head.trim_end().ends_with('/') {
                if let Some((child, _)) = body.trim_start().strip_prefix("<node ")?.split_once('>') {
                    if attr(child, "package") == PACKAGE && attr(child, "bounds") == raw
                        && attr(child, "resource-id").is_empty() {
                        description = attr(child, "content-desc");
                    }
                }
            }
        }
        Some(Node {
            text: attr(head, "text"),
            description,
            resource_id,
            selected: attr(head, "selected") == "true" || attr(head, "checked") == "true",
            bounds: [numbers[0], numbers[1], numbers[2], numbers[3]],
        })
    }).collect()
}

fn dump() -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/game_mode.xml", 5)
}

fn capture(root: &Path, name: &str) -> Result<String, String> {
    let xml = dump()?;
    fs::write(root.join(format!("{name}.xml")), &xml).map_err(|e| e.to_string())?;
    screenshot(root, name)?;
    Ok(xml)
}

fn screenshot(root: &Path, name: &str) -> Result<(), String> {
    let image = adb(&["exec-out", "screencap", "-p"])?;
    if !image.status.success() || !image.stdout.starts_with(b"\x89PNG") {
        return Err(format!("{name}: screenshot not available"));
    }
    fs::write(root.join(format!("{name}.png")), image.stdout).map_err(|e| e.to_string())
}

fn find_node(xml: &str, selector: &str) -> Option<Node> {
    nodes(xml).into_iter().find(|node| node.resource_id.rsplit('/').next() == Some(selector))
}

fn tap(node: &Node) -> Result<(), String> {
    let x = (node.bounds[0] + node.bounds[2]) / 2;
    let y = (node.bounds[1] + node.bounds[3]) / 2;
    cmd(&["shell", "input", "tap", &x.to_string(), &y.to_string()])?;
    sleep(Duration::from_millis(700));
    Ok(())
}

fn tap_id(root: &Path, selector: &str) -> Result<(), String> {
    for _ in 0..12 {
        let xml = dump()?;
        if android_launcher_overlay::wait_once(root, &xml, cmd)? { continue; }
        if let Some(node) = find_node(&xml, selector) { return tap(&node); }
        sleep(Duration::from_millis(450));
    }
    Err(format!("Missing enabled timer control {selector}"))
}

fn alarm_snapshot() -> Result<String, String> {
    cmd(&["shell", "dumpsys", "alarm"])
}

fn game_alarm_pending(report: &str) -> Result<bool, String> {
    // Historical delivery and cancellation entries survive a real cancel.
    let (live, _) = report.split_once("Pending user blocked background alarms:")
        .ok_or("Incomplete alarm dump: active section has no closing boundary")?;
    let (_, pending) = live.split_once(" pending alarms:")
        .or_else(|| live.split_once("Pending alarm batches:"))
        .or_else(|| live.split_once("Pending alarms:"))
        .ok_or("Missing active alarm section in dumpsys alarm")?;
    let active_tag = format!("tag=*walarm*:{GAME_ACTION}");
    Ok(pending.lines().any(|line| line.trim() == active_tag))
}

fn game_notification_key(keys: &str) -> Result<Option<&str>, String> {
    if keys.contains("Unknown command") || keys.contains("Exception") {
        return Err("Android did not provide the active notification list".into());
    }
    Ok(keys.lines().map(str::trim).find(|key| {
        let mut parts = key.split('|');
        parts.next() == Some("0") && parts.next() == Some(PACKAGE)
            && parts.next() == Some("78001")
    }))
}

fn current_notification() -> Result<Option<String>, String> {
    let keys = cmd(&["shell", "cmd", "notification", "list"])?;
    Ok(game_notification_key(&keys)?.map(str::to_owned))
}

// A posted notification or an alarm scheduled for the next interval says
// nothing about playback. Count only SoundPool's successful BREAK starts.
fn one_break_stream(log: &str, observed_at: i64) -> Result<u32, String> {
    let mut starts = log.lines().filter_map(|line| {
        let epoch = line.split_whitespace().next()?.split('.').next()?.parse::<i64>().ok()?;
        let (_, message) = line.split_once("TimerBell")?;
        let (_, stream) = message.split_once(": started slot=1 kind=BREAK stream=")?;
        let stream = stream.trim().parse::<u32>().ok()?;
        (stream != 0 && (-3..=12).contains(&(observed_at - epoch))).then_some(stream)
    });
    let id = starts.next().ok_or("No successful break bell near notification 78001")?;
    if starts.next().is_some() { return Err("Duplicate game break bell".into()); }
    Ok(id)
}

fn verify_break_bell(root: &Path) -> Result<(), String> {
    let observed = cmd(&["shell", "date", "+%s"])?.trim().parse::<i64>()
        .map_err(|e| format!("Cannot read emulator clock: {e}"))?;
    // The card can appear before the short asynchronous sample load completes.
    sleep(Duration::from_millis(1500));
    let pid = cmd(&["shell", "pidof", "-s", PACKAGE])?.trim().parse::<u32>()
        .map_err(|e| format!("Cannot identify timer process: {e}"))?;
    let log = cmd(&["logcat", "-d", "-v", "epoch", &format!("--pid={pid}"), "-s", "TimerBell:I"])?;
    fs::write(root.join("10_game_bell.log"), format!("pid={pid} observed_at={observed}\n{log}"))
        .map_err(|e| e.to_string())?;
    let audio = cmd(&["shell", "dumpsys", "audio"])?;
    fs::write(root.join("10_game_audio.txt"), audio).map_err(|e| e.to_string())?;
    let stream = one_break_stream(&log, observed)?;
    println!("One game BREAK bell started for slot 1, pid={pid}, SoundPool stream={stream}.");
    Ok(())
}

fn observe_reminder(root: &Path, resumed: Instant) -> Result<(), String> {
    // The first few active seconds precede restart and pause. Allow for
    // emulator scheduling and the platform's inexact alarm fallback.
    let delivered = loop {
        if let Some(key) = current_notification()? { break key; }
        if resumed.elapsed() > Duration::from_secs(900) {
            return Err("No visible game reminder within 15 minutes of resume".into());
        }
        sleep(Duration::from_secs(5));
    };
    let seconds = resumed.elapsed().as_secs();
    fs::write(root.join("game_reminder_elapsed.txt"), format!("seconds_after_resume={seconds}\n"))
        .map_err(|e| e.to_string())?;
    if seconds < 480 { return Err(format!("Unexpected early reminder {seconds}s after resume")); }
    verify_break_bell(root)?;
    cmd(&["shell", "cmd", "statusbar", "expand-notifications"])?;
    sleep(Duration::from_millis(900));
    // The system shade updates the elapsed time continuously, so UIAutomator
    // cannot reliably wait for idle. Require the same live notification key
    // on both sides of the actual screenshot. App controls still require XML.
    let result = (|| -> Result<(), String> {
        screenshot(root, "10_game_reminder_delivered")?;
        if current_notification()?.as_ref() != Some(&delivered) {
            return Err("The game notification vanished during screen capture".into());
        }
        fs::write(root.join("10_game_reminder_delivered.txt"), &delivered).map_err(|e| e.to_string())
    })();
    cmd(&["shell", "cmd", "statusbar", "collapse"])?;
    result?;
    wait_alarm(true, root, "10_game_next_alarm")?;
    println!("Visible game notification 78001 after {seconds}s from resume, next alarm armed.");
    Ok(())
}

fn wait_alarm(expected: bool, root: &Path, phase: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(12);
    let mut last = String::new();
    while Instant::now() < deadline {
        last = alarm_snapshot()?;
        let present = game_alarm_pending(&last).inspect_err(|_| {
            let _ = fs::write(root.join(format!("{phase}_unreadable.txt")), &last);
        })?;
        if present == expected {
            fs::write(root.join(format!("{phase}_alarm.txt")), &last).map_err(|e| e.to_string())?;
            return Ok(());
        }
        sleep(Duration::from_millis(550));
    }
    fs::write(root.join(format!("{phase}_alarm_unexpected.txt")), &last).map_err(|e| e.to_string())?;
    Err(format!("{phase}: game alarm expected present={expected}, observed alarm receiver={}",
        game_alarm_pending(&last)?))
}

fn require_selected(xml: &str, expected: &str) -> Result<(), String> {
    for id in [MODE_WORK_ID, MODE_GAME_ID] {
        let node = find_node(xml, id)
            .ok_or_else(|| format!("Mode selector {id} is not visible or enabled"))?;
        if node.description.trim().is_empty() || node.selected != (id == expected) {
            return Err(format!("Expected only {expected} selected, got {id}: {node:?}"));
        }
    }
    Ok(())
}

fn capture_mode(root: &Path, name: &str, expected: &str) -> Result<(), String> {
    for _ in 0..12 {
        let xml = dump()?;
        if android_launcher_overlay::wait_once(root, &xml, cmd)? { continue; }
        if require_selected(&xml, expected).is_ok() { break; }
        sleep(Duration::from_millis(450));
    }
    require_selected(&capture(root, name)?, expected)
}

mod android_launcher_ready;

fn run(root: &Path) -> Result<(), String> {
    cmd(&["wait-for-device"])?;
    let package = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    installed_version(&package)?;
    let sdk = cmd(&["shell", "getprop", "ro.build.version.sdk"])?;
    if sdk.trim() != "35" { return Err(format!("Expected Android API 35, observed {}", sdk.trim())); }

    cmd(&["shell", "pm", "clear", PACKAGE])?;
    cmd(&["shell", "pm", "grant", PACKAGE, "android.permission.POST_NOTIFICATIONS"])?;
    android_launcher_ready::await_home(root)?;
    let _ = cmd(&["logcat", "-c"]);
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    cmd(&["shell", "cmd", "locale", "set-app-locales", PACKAGE, "--user", "0", "--locales", "zh-CN"])?;
    let locale = cmd(&["shell", "cmd", "locale", "get-app-locales", PACKAGE, "--user", "0"])?;
    fs::write(root.join("app_locales.txt"), locale).map_err(|e| e.to_string())?;

    capture_mode(root, "01_home_default_work", MODE_WORK_ID)?;
    tap_id(root, MODE_GAME_ID)?;
    capture_mode(root, "02_game_mode_selected", MODE_GAME_ID)?;

    tap_id(root, "focus_timer_start")?;
    let started = capture(root, "03_game_timer_started")?;
    wait_alarm(true, root, "04_game_alarm_scheduled")?;
    android_timer_frames::running(root, &started)?;

    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(2));
    capture_mode(root, "05_game_mode_after_restart", MODE_GAME_ID)?;
    wait_alarm(true, root, "06_game_alarm_rearmed_after_restart")?;

    tap_id(root, "focus_timer_pause")?;
    let paused = capture(root, "07_game_timer_paused")?;
    wait_alarm(false, root, "08_game_alarm_cancelled_while_paused")?;
    android_timer_frames::paused(root, &paused)?;

    let resumed = Instant::now();
    tap_id(root, "focus_timer_resume")?;
    capture(root, "09_game_timer_resumed")?;
    wait_alarm(true, root, "10_game_alarm_rearmed_after_resume")?;
    cmd(&["shell", "input", "keyevent", "KEYCODE_HOME"])?;
    observe_reminder(root, resumed)?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;

    tap_id(root, MODE_WORK_ID)?;
    capture_mode(root, "11_work_mode_restored", MODE_WORK_ID)?;
    wait_alarm(false, root, "12_game_alarm_cancelled_on_work_switch")?;
    if current_notification()?.is_some() {
        return Err("A stale game reminder remained after switching back to work".into());
    }

    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(2));
    capture_mode(root, "13_work_mode_after_restart", MODE_WORK_ID)?;
    android_timer_frames::scroll(root)?;

    let runtime = cmd(&["logcat", "-d", "-s", "AndroidRuntime:E"])?;
    fs::write(root.join("android_runtime.log"), &runtime).map_err(|e| e.to_string())?;
    if runtime.contains("FATAL EXCEPTION") {
        return Err("The game-mode exercise produced an AndroidRuntime fatal exception".into());
    }
    Ok(())
}

fn main() {
    let root = env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("game_mode_evidence"));
    if let Err(error) = fs::create_dir_all(&root) {
        eprintln!("Could not create evidence directory: {error}");
        std::process::exit(2);
    }
    let result = run(&root);
    if result.is_err() {
        let _ = capture(&root, "failure");
        if let Ok(events) = cmd(&["logcat", "-b", "events", "-d", "-s", "am_anr:I"]) {
            let _ = fs::write(root.join("failure_anrs.txt"), events);
        }
    }
    let report = match &result {
        Ok(()) => format!(
            "# Android {VERSION} work/game mode acceptance\n\n\
             PASS: signed candidate installed on API 35; work is the default; \
             game mode selection persisted across force-stop; the ten-minute alarm \
             was present while running, re-armed after restart and resume, cancelled \
             on pause and work-mode switch; the background game notification coincided \
             with one successful BREAK SoundPool stream (no physical speaker test), the next \
             interval was armed and switching to work cleared the notification; work mode survived restart. \
             Screenshots, accessibility hierarchies, alarm dumps and runtime logs are attached.\n"
        ),
        Err(error) => format!(
            "# Android {VERSION} work/game mode acceptance\n\n\
             FAILED / NOT VERIFIED: {error}\n\
             Do not treat this candidate as device-accepted.\n"
        ),
    };
    let _ = fs::write(root.join("report.md"), &report);
    println!("{report}");
    if result.is_err() { std::process::exit(1); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notification_requires_one_fresh_successful_break_stream_for_the_same_slot() {
        let start = "1797038601.111 9042 9088 I TimerBell: started slot=1 kind=BREAK stream=7";
        assert_eq!(one_break_stream(start, 1797038606), Ok(7));
        assert!(one_break_stream("", 1797038606).is_err());
        assert!(one_break_stream(start, 1797039201).is_err());
        for invalid in [start.replace("BREAK", "FOCUS"), start.replace("slot=1", "slot=2"),
            start.replace("stream=7", "stream=0"), start.replace("started", "canceled"),
            format!("{start}\n{start}")] {
            assert!(one_break_stream(&invalid, 1797038606).is_err());
        }
    }
    #[test]
    fn only_a_live_game_notification_for_the_active_emulator_user_counts() {
        let key = format!("0|{PACKAGE}|78001|null|10281");
        assert_eq!(game_notification_key(&key).unwrap(), Some(key.as_str()));
        assert!(game_notification_key(&key.replace("78001", "78002")).unwrap().is_none());
        assert!(game_notification_key(&key.replace(PACKAGE, "com.example")).unwrap().is_none());
        assert!(game_notification_key(&format!("1{key}")).unwrap().is_none());
        assert!(game_notification_key("Unknown command").is_err());
    }
    #[test]
    fn mode_requires_exclusive_selection_independent_of_language() {
        let control = |id: &str, checked: bool, label: &str| format!(
            r#"<node package="{PACKAGE}" resource-id="{id}" enabled="true" bounds="[0,1][128,130]" content-desc="{label}" checkable="true" checked="{checked}"/>"#);
        let work = control(MODE_WORK_ID, true, "Work mode selected");
        let game = control(MODE_GAME_ID, false, "Select game mode");
        let home = work.clone() + &game;
        assert!(require_selected(&home, MODE_WORK_ID).is_ok());
        assert!(require_selected(&home, MODE_GAME_ID).is_err());
        assert!(require_selected(&(work + &control(MODE_GAME_ID, true, "游戏模式")), MODE_WORK_ID).is_err());
        assert!(require_selected(&game, MODE_GAME_ID).is_err());
    }
    #[test]
    fn radio_name_must_belong_to_the_same_control() {
        let tree = format!(r#"<node package="{PACKAGE}" resource-id="{MODE_WORK_ID}" enabled="true" checkable="true" checked="true" bounds="[517,690][664,816]"><node package="{PACKAGE}" content-desc="工作" bounds="[517,690][664,816]" /></node>
            <node package="{PACKAGE}" resource-id="{MODE_GAME_ID}" enabled="true" checkable="true" checked="false" bounds="[664,690][811,816]" content-desc="游戏"/>"#);
        assert!(require_selected(&tree, MODE_WORK_ID).is_ok());
        assert!(require_selected(&tree.replacen("517,690", "516,690", 1), MODE_WORK_ID).is_err());
        assert!(require_selected(&tree.replace("checked=\"true\"", "checked=\"false\""), MODE_WORK_ID).is_err());
    }

    #[test]
    fn cancelled_alarm_history_cannot_stand_in_for_pending_delivery() {
        let tag = format!("tag=*walarm*:{GAME_ACTION}");
        let report = |pending: &str| format!(
            "  1 pending alarms: \n    RTC_WAKEUP #1: Alarm{{...}}\n      {pending}\n  Pending user blocked background alarms: \n{tag}\n");
        assert_eq!(game_alarm_pending(&report(&tag)), Ok(true));
        assert_eq!(game_alarm_pending(&report("tag=*walarm*:another.action")), Ok(false));
        assert!(game_alarm_pending(&tag).is_err());
    }
}
