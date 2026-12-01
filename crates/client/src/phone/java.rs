//! Calling Android's own (Java) side from the game through JNI, with the
//! activity the game runs in (Bevy keeps its `AndroidApp`): opening the
//! browser, the clipboard and the screen's insets.

use bevy::android::ANDROID_APP;
use jni::objects::JObject;
use jni::{JNIEnv, JavaVM};

/// The most Java objects one call makes, freed when it ends.
const LOCAL_REFERENCES: i32 = 32;

/// Runs `call` with Java and the game's activity, on whichever thread this
/// is (attached to Java for the call if it wasn't). Objects it makes are
/// freed afterwards. An error says what went wrong; a Java exception is
/// logged and cleared, so later calls still work.
pub(crate) fn with_activity<T>(
    call: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>,
) -> Result<T, String> {
    let app = ANDROID_APP.get().ok_or("no Android app")?;
    // SAFETY: the app's own Java VM, which lasts as long as the game.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    // SAFETY: the app's own activity, a global reference kept by GameActivity.
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let result = env.with_local_frame(LOCAL_REFERENCES, |env| call(env, &activity));
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_describe();
        let _ = env.exception_clear();
    }
    result.map_err(|error| error.to_string())
}
