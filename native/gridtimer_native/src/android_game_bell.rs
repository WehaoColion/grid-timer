//! Choose one audio owner for a game break. Android retains user-selected
//! ringtones, muted channels and channels below default importance.
use jni::objects::JClass;
use jni::sys::{jboolean, jint, JNI_TRUE};
use jni::JNIEnv;

const IMPORTANCE_DEFAULT: i32 = 3;
const USER_SOUND_API: i32 = 30;

fn use_break_bell(api: i32, importance: i32, user_set_sound: bool, default_uri: bool) -> bool {
    if importance < IMPORTANCE_DEFAULT {
        return false;
    }
    if api >= USER_SOUND_API {
        // OEMs can resolve the default sound to a device-specific URI.
        !user_set_sound
    } else {
        // Older Android cannot report who changed the channel. Preserve both
        // a null URI (silent) and any non-default URI (custom ringtone).
        default_uri
    }
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeUseGameBreakBell(
    _env: JNIEnv,
    _class: JClass,
    api: jint,
    importance: jint,
    user_set_sound: jboolean,
    default_uri: jboolean,
) -> jboolean {
    use_break_bell(
        api,
        importance,
        user_set_sound == JNI_TRUE,
        default_uri == JNI_TRUE,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::use_break_bell;

    #[test]
    fn default_channel_rings_but_user_sound_and_quiet_channels_stay_with_android() {
        for api in [30, 35, 36] {
            for default_uri in [false, true] {
                assert!(use_break_bell(api, 3, false, default_uri));
                assert!(!use_break_bell(api, 4, true, default_uri));
                assert!(!use_break_bell(api, 2, false, default_uri));
                assert!(!use_break_bell(api, 0, false, default_uri));
            }
        }
        assert!(use_break_bell(26, 3, false, true));
        assert!(!use_break_bell(29, 3, false, false));
        assert!(!use_break_bell(29, 1, false, true));
    }
}
