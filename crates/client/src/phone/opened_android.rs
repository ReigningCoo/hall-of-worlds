//! Android: the address that opened the app, told by `MainActivity` (its
//! `openedAt`) on Android's own thread: how a login in the browser comes back.

use jni::JNIEnv;
use jni::objects::{JClass, JString};

/// `MainActivity.openedAt`: Java finds it in the library by this name. The
/// address holds a login's receipt, so it is never logged.
#[unsafe(no_mangle)]
extern "system" fn Java_com_hallofworlds_game_MainActivity_openedAt(
    mut env: JNIEnv,
    _class: JClass,
    address: JString,
) {
    let read = env.get_string(&address).map(String::from);
    match read {
        Ok(address) => crate::common::browser::app_address::app_opened_at(address),
        Err(error) => bevy::log::warn!("Can't read what opened the app: {error}"),
    }
}
