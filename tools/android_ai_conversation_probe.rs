// v3.0.2.45 - Require fresh, complete accessibility evidence.
// v3.0.2.39 - Compact AI conversation layout, independent history and real emulator gate.
//! Real Android emulator smoke test for AI conversation entry and recovery controls.
//! Without a configured provider, this verifies the interface, not remote inference.
use std::{env, fs, path::{Path, PathBuf}, process::{Command, Output}, thread::sleep, time::Duration};

const PACKAGE: &str = "com.ofairyo.gridtimer";
const ACTIVITY: &str = "com.ofairyo.gridtimer/.MainActivity";
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
use android_release_identity::installed_version;

fn adb(args: &[&str]) -> Result<Output, String> {
    Command::new("adb").args(args).output().map_err(|e| e.to_string())
}
fn cmd(args: &[&str]) -> Result<String, String> {
    let output = adb(args)?;
    if !output.status.success() {
        return Err(format!("adb {:?}: {}", args, String::from_utf8_lossy(&output.stderr)));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
mod android_fresh_hierarchy;
mod android_launcher_overlay;
mod android_ai_probe_text;
use android_ai_probe_text::{composer_visible, image_action_visible, COMPOSER_LABELS};
fn dump() -> Result<String, String> {
    android_fresh_hierarchy::fresh_hierarchy(cmd, "/sdcard/ai_chat.xml", 6)
}
#[derive(Clone)]
struct Item {
    label: String,
    description: String,
    package: String,
    id: String,
    enabled: bool,
    bounds: [i32; 4],
}
fn attribute(s: &str, key: &str) -> String {
    let prefix = format!("{key}=\"");
    s.find(&prefix).and_then(|n| {
        let value = &s[n + prefix.len()..];
        value.find('"').map(|end| value[..end].to_owned())
    }).unwrap_or_default()
}
fn items(xml: &str) -> Vec<Item> {
    xml.split("<node ").skip(1).filter_map(|x| {
        let head = x.split('>').next()?;
        let text = attribute(head, "text");
        let description = attribute(head, "content-desc");
        let raw = attribute(head, "bounds");
        let numbers: Vec<i32> = raw.split(|c: char| !c.is_ascii_digit() && c != '-')
            .filter(|w| !w.is_empty()).filter_map(|w| w.parse().ok()).collect();
        if numbers.len() != 4 { return None; }
        Some(Item {
            label: text, description, package: attribute(head, "package"),
            id: attribute(head, "resource-id"), enabled: attribute(head, "enabled") == "true",
            bounds: [numbers[0], numbers[1], numbers[2], numbers[3]],
        })
    }).collect()
}
fn visible(item: &Item) -> bool {
    item.bounds[2]>item.bounds[0] && item.bounds[3]>item.bounds[1]
}
fn exact<'a>(nodes:&'a [Item], labels:&[&str])->Option<&'a Item>{
    nodes.iter().find(|n| n.package==PACKAGE && n.enabled && visible(n) &&
        (labels.contains(&n.label.as_str()) || labels.contains(&n.description.as_str())))
}
fn by_id<'a>(nodes:&'a [Item], id:&str)->Option<&'a Item>{
    nodes.iter().find(|n|n.package==PACKAGE && n.enabled && visible(n) && n.id.rsplit('/').next()==Some(id))
}
fn tap_node(item: &Item)->Result<(),String>{
    let x=(item.bounds[0]+item.bounds[2])/2;
    let y=(item.bounds[1]+item.bounds[3])/2;
    cmd(&["shell","input","tap",&x.to_string(),&y.to_string()])?;
    sleep(Duration::from_millis(900));
    Ok(())
}
fn tap_label(labels:&[&str])->Result<bool,String>{
    if let Some(item)=exact(&items(&dump()?),labels) {tap_node(item)?; Ok(true)} else {Ok(false)}
}
fn chat_visible(nodes:&[Item])->bool {
    exact(nodes,&["AI 问答","AI chat","AI Q&A"]).is_some() &&
        exact(nodes,&["新对话","New chat"]).is_some() && exact(nodes,&["历史","History"]).is_some()
}

#[derive(Debug,PartialEq)]
enum EntryAction { Ready, Notification, OpenChat, SelectNotebook, Scroll, Wait }
fn entry_action(nodes:&[Item], selected:bool, opening:bool) -> EntryAction {
    if chat_visible(nodes) {return EntryAction::Ready;}
    if nodes.iter().any(|n| matches!(n.package.as_str(),"com.google.android.permissioncontroller"|"com.android.permissioncontroller") &&
        n.id.ends_with("/permission_message") && (n.label.contains("notifications") || n.label.contains("通知"))) {
        return EntryAction::Notification;
    }
    if opening {return EntryAction::Wait;}
    if by_id(nodes,"knowledge_start_ai_chat").is_some(){return EntryAction::OpenChat;}
    if !selected && (by_id(nodes,"home_nav_notebook").is_some() || exact(nodes,&["知识","Knowledge"]).is_some()) {
        return EntryAction::SelectNotebook;
    }
    if selected && nodes.iter().any(|n| n.package==PACKAGE && visible(n)) {EntryAction::Scroll}
    else {EntryAction::Wait}
}
fn open_chat(dir:&Path)->Result<String,String>{
    let mut selected=false;
    let mut opening=false;
    let mut scrolls=0;
    let mut log=String::new();
    for round in 0..32 {
        let xml=dump()?;
        if android_launcher_overlay::wait_once(dir, &xml, cmd)? {continue;}
        let nodes=items(&xml);
        let action=entry_action(&nodes, selected, opening);
        let packages=nodes.iter().map(|n|n.package.as_str()).collect::<std::collections::BTreeSet<_>>();
        let ids=nodes.iter().filter(|n|visible(n) && !n.id.is_empty() && (n.package==PACKAGE || n.package.ends_with(".permissioncontroller")))
            .map(|n|n.id.as_str()).take(30).collect::<Vec<_>>();
        let line=format!("step={round} action={action:?} packages={packages:?} controls={ids:?}\n");
        print!("{line}"); log.push_str(&line);
        fs::write(dir.join("entry_navigation.txt"),&log).map_err(|e|e.to_string())?;
        match action {
            EntryAction::Ready => return Ok(xml),
            EntryAction::Notification => {
                // Dismiss the first-launch overlay with system Back, preserving its permission state.
                cmd(&["shell","input","keyevent","KEYCODE_BACK"])?;
                sleep(Duration::from_millis(650));
            }
            EntryAction::SelectNotebook => {
                tap_node(by_id(&nodes,"home_nav_notebook").or_else(||exact(&nodes,&["知识","Knowledge"])).unwrap())?;
                selected=true;
            }
            EntryAction::OpenChat => {
                tap_node(by_id(&nodes,"knowledge_start_ai_chat").unwrap())?;
                opening=true;
            }
            EntryAction::Scroll => {
                if scrolls>=12 {break;}
                let right=nodes.iter().filter(|n|n.package==PACKAGE).map(|n|n.bounds[2]).max().unwrap_or(0);
                let bottom=nodes.iter().filter(|n|n.package==PACKAGE).map(|n|n.bounds[3]).max().unwrap_or(0);
                if right<=0 || bottom<=0 {return Err("Missing notebook viewport bounds".into());}
                let x=(right/2).to_string(); let start=(bottom*3/4).to_string(); let end=(bottom*2/5).to_string();
                cmd(&["shell","input","swipe",&x,&start,&x,&end,"540"])?;
                sleep(Duration::from_millis(450));scrolls+=1;
            }
            EntryAction::Wait => sleep(Duration::from_millis(500)),
        }
    }
    capture(dir,"02_ai_dialog");
    Err(format!("Could not reach the AI dialog and its history and new-chat actions: notebook_selected={selected}, entry_tapped={opening}, scrolls={scrolls}"))
}
fn capture(dir: &Path, label: &str) {
    if let Ok(xml) = dump() { let _ = fs::write(dir.join(format!("{label}.xml")), xml); }
    if let Ok(output) = adb(&["exec-out", "screencap", "-p"]) {
        if output.status.success() && output.stdout.starts_with(b"\x89PNG") {
            let _ = fs::write(dir.join(format!("{label}.png")), output.stdout);
        }
    }
}
fn run(dir: &Path) -> Result<String, String> {
    cmd(&["wait-for-device"])?;
    let metadata = cmd(&["shell", "dumpsys", "package", PACKAGE])?;
    let version = installed_version(&metadata)?;
    println!("Verifying installed Android {version}");
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    sleep(Duration::from_secs(7));
    capture(dir, "01_app_started");
    let opened=open_chat(dir)?;
    capture(dir, "02_ai_dialog");
    // Composer and attachment/send controls must be visible without scrolling.
    if !composer_visible(&opened) {
        return Err("Compact composer is not visible on initial chat viewport in either supported language".into());
    }
    if !image_action_visible(&opened) {
        return Err("Image attachment action is not visible beside composer in either supported language".into());
    }
    if !tap_label(&["历史", "History"])? { return Err("History action is not tappable".into()); }
    sleep(Duration::from_millis(700));
    capture(dir, "03_history");
    let history = dump()?;
    if !(history.contains("历史对话") || history.contains("Chat history")) {
        return Err("History list was not displayed".into());
    }
    if composer_visible(&history) {
        return Err("History view still displays the chat composer".into());
    }
    if !tap_label(&["返回对话", "Back to chat"])? { return Err("History return action is not tappable".into()); }
    capture(dir, "03b_returned_chat");
    if !tap_label(&["新对话", "New chat"])? { return Err("New-chat action is not tappable".into()); }
    capture(dir, "04_new_chat");
    if !(dump()?.contains("新对话") || dump()?.contains("New chat")) {
        return Err("New-chat did not keep the AI interface open".into());
    }
    if !tap_label(COMPOSER_LABELS)? { return Err("Composer is not tappable".into()); }
    cmd(&["shell","input","text","TenRateUIcheck"])?;
    let editing = dump()?;
    capture(dir, "05_composer_ime");
    if !editing.contains("TenRateUIcheck") {
        return Err("Real keyboard input did not reach composer".into());
    }
    cmd(&["shell", "input", "keyevent", "4"])?;
    if cmd(&["shell", "pidof", PACKAGE])?.trim().is_empty() {
        return Err("App process exited while navigating the AI conversation".into());
    }
    Ok("Signed candidate installed and launched; compact composer, independent history, return, new-chat and real keyboard input verified. Real multi-turn inference and persistence require configured API credentials.".into())
}
#[cfg(test)]
mod navigation_tests {
    use super::*;
    fn xml_node(package:&str,label:&str,id:&str)->String {
        format!(r#"<node package="{package}" enabled="true" text="{label}" resource-id="{id}" bounds="[20,20][120,100]"/>"#)
    }
    #[test]
    fn visible_dock_does_not_reset_a_notebook_that_needs_scrolling() {
        let dock=xml_node(PACKAGE,"知识","home_nav_notebook");
        let first=items(&dock);
        assert_eq!(entry_action(&first,false,false),EntryAction::SelectNotebook);
        assert_eq!(entry_action(&first,true,false),EntryAction::Scroll);
        let other=xml_node("com.example.other","开始对话","knowledge_start_ai_chat");
        assert_eq!(entry_action(&items(&(dock.clone()+&other)),true,false),EntryAction::Scroll);
        let real=xml_node(PACKAGE,"AI 对话","knowledge_start_ai_chat");
        assert_eq!(entry_action(&items(&(dock+&real)),true,false),EntryAction::OpenChat);
        assert_eq!(entry_action(&items(&real),true,true),EntryAction::Wait);
    }
    #[test]
    fn entry_requires_visible_controls_in_the_app_and_handles_first_launch_overlay() {
        let dialog=xml_node(PACKAGE,"AI 问答","")+&xml_node(PACKAGE,"新对话","")+&xml_node(PACKAGE,"历史","");
        assert_eq!(entry_action(&items(&dialog),true,true),EntryAction::Ready);
        assert_ne!(entry_action(&items(&dialog.replace("历史","历史记录示例")),true,true),EntryAction::Ready);
        assert_ne!(entry_action(&items(&dialog.replace(PACKAGE,"android")),true,true),EntryAction::Ready);
        let prompt=xml_node("com.android.permissioncontroller","Allow tenfold to send you notifications?","com.android.permissioncontroller:id/permission_message");
        assert_eq!(entry_action(&items(&prompt),false,false),EntryAction::Notification);
    }
}
fn main() {
    let dir = env::args_os().nth(1).map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("ai_chat_evidence"));
    fs::create_dir_all(&dir).expect("create evidence folder");
    let result = run(&dir);
    capture(&dir, "05_final");
    let report = match &result {
        Ok(info) => format!("# AI conversation emulator acceptance\n\n{info}\n\nOverall: PASS (UI smoke only)\n"),
        Err(error) => format!("# AI conversation emulator acceptance\n\n{error}\n\nOverall: FAILED\n"),
    };
    fs::write(dir.join("report.md"), &report).expect("write report");
    println!("{report}");
    if result.is_err() { std::process::exit(1); }
}
