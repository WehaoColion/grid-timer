//! Establish a verified root shell before a signed-APK fixture starts.
fn transient(error: &str) -> bool {
    let message = error.to_ascii_lowercase();
    if message.split_once("device 'emulator-")
        .and_then(|(_, rest)| rest.split_once("' not found"))
        .is_some_and(|(port, _)| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit())) {
        return true;
    }
    ["unable to connect for root: closed", "device offline", "device still connecting",
     "no devices/emulators found", "device not found", "transport error",
     "connection reset", "error: closed", "adb readiness command timed out"]
        .iter().any(|needle| message.contains(needle))
}

pub fn ensure_rooted(
    mut command: impl FnMut(&[&str]) -> Result<String, String>,
    mut pause: impl FnMut(),
) -> Result<(), String> {
    let mut last = String::from("root shell not yet verified");
    for attempt in 0..12 {
        match command(&["shell", "id", "-u"]) {
            Ok(uid) if uid.trim() == "0" => return Ok(()),
            Ok(uid) if uid.trim().parse::<u32>().is_ok() => {
                match command(&["root"]) {
                    Ok(response) => {
                        if response.to_ascii_lowercase().contains("cannot run as root") {
                            return Err(format!("Emulator root denied: {response}"));
                        }
                        last = format!("Root requested; waiting for UID 0: {response}");
                    }
                    Err(error) if transient(&error) => last = error,
                    Err(error) => return Err(error),
                }
            }
            Ok(uid) => return Err(format!("Unexpected emulator UID response: {uid:?}")),
            Err(error) if transient(&error) => last = error,
            Err(error) => return Err(error),
        }
        eprintln!("Emulator root readiness attempt {}: {}", attempt + 1, last.trim());
        if attempt < 11 { pause(); }
    }
    Err(format!("Emulator root readiness exhausted without verified UID 0: {last}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn historical_closed_root_transport_recovers_only_after_uid_zero() {
        let mut steps = std::collections::VecDeque::from([
            (vec!["shell", "id", "-u"], Ok("2000".to_string())),
            (vec!["root"], Err("adb: unable to connect for root: closed".to_string())),
            (vec!["shell", "id", "-u"], Err("adb: device 'emulator-5554' not found".to_string())),
            (vec!["shell", "id", "-u"], Err("adb: device offline".to_string())),
            (vec!["shell", "id", "-u"], Ok("0".to_string())),
        ]);
        assert!(ensure_rooted(|args| {
            let (expected, result) = steps.pop_front().expect("unexpected ADB command");
            assert_eq!(args, expected.as_slice());
            result
        }, || {}).is_ok());
        assert!(steps.is_empty());
    }

    #[test]
    fn root_denial_and_unrecovered_transport_never_pass() {
        assert!(!transient("adb: device 'phone' not found"));
        assert!(ensure_rooted(|args| {
            if args == ["root"] { Ok("adbd cannot run as root in production builds".into()) }
            else { Ok("2000".into()) }
        }, || {}).unwrap_err().contains("root denied"));
        let mut attempts = 0;
        assert!(ensure_rooted(|_| { attempts += 1; Err("adb: device offline".into()) },
            || {}).unwrap_err().contains("without verified UID 0"));
        assert_eq!(attempts, 12);
    }
}
