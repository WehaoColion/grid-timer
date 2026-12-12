//! A one-time recovery for the emulator's launcher, never for the tested app.
use std::{fs::File, io::Write, path::Path, thread::sleep, time::Duration};

fn launcher_button(xml: &str) -> Option<(i32, i32)> {
    let nodes = || {
        xml.split("<node ")
            .skip(1)
            .filter_map(|n| n.split_once('>').map(|x| x.0))
            .filter(|n| n.contains("package=\"android\"") && n.contains("enabled=\"true\""))
    };
    let mut titles = nodes().filter(|n| n.contains("resource-id=\"android:id/alertTitle\""));
    if !titles
        .next()?
        .contains("text=\"Pixel Launcher isn't responding\"")
        || titles.next().is_some()
    {
        return None;
    }
    let node = nodes().find(|n| {
        n.contains("resource-id=\"android:id/aerr_wait\"") && n.contains("clickable=\"true\"")
    })?;
    let raw = node.split_once("bounds=\"")?.1.split_once('"')?.0;
    let values: Vec<i32> = raw
        .split(['[', ']', ','])
        .filter(|s| !s.is_empty())
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    let [l, t, r, b] = values.as_slice() else {
        return None;
    };
    (*l >= 0 && *t >= 0 && r > l && b > t).then(|| (l + (r - l) / 2, t + (b - t) / 2))
}

pub fn wait_once(
    dir: &Path,
    xml: &str,
    command: impl FnOnce(&[&str]) -> Result<String, String>,
) -> Result<bool, String> {
    let Some((x, y)) = launcher_button(xml) else {
        return Ok(false);
    };
    File::create_new(dir.join("launcher_overlay.xml"))
        .and_then(|mut file| file.write_all(xml.as_bytes()))
        .map_err(|e| format!("Repeated or unrecordable Pixel Launcher hang: {e}"))?;
    command(&["shell", "input", "tap", &x.to_string(), &y.to_string()])?;
    sleep(Duration::from_millis(900));
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_hangs_and_close_buttons_are_never_acknowledged() {
        let dialog = r#"<node package="android" enabled="true" text="Pixel Launcher isn't responding" resource-id="android:id/alertTitle" />
            <node package="android" enabled="true" clickable="true" resource-id="android:id/aerr_wait" bounds="[70,1296][1010,1422]" />"#;
        assert_eq!(launcher_button(dialog), Some((540, 1359)));
        assert_eq!(
            launcher_button(&dialog.replace("Pixel Launcher", "tenfold")),
            None
        );
        assert_eq!(
            launcher_button(&dialog.replace("aerr_wait", "aerr_close")),
            None
        );
        assert_eq!(
            launcher_button(&dialog.replace("enabled=\"true\"", "enabled=\"false\"")),
            None
        );
    }
}
