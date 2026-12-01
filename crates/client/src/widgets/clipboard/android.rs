//! Android's clipboard: the activity's `ClipboardManager`, plain text only.

use jni::JNIEnv;
use jni::objects::{JObject, JString, JValue};

use crate::phone::java::with_activity;

fn manager<'local>(
    env: &mut JNIEnv<'local>,
    activity: &JObject,
) -> jni::errors::Result<JObject<'local>> {
    let name = env.new_string("clipboard")?;
    env.call_method(
        activity,
        "getSystemService",
        "(Ljava/lang/String;)Ljava/lang/Object;",
        &[JValue::Object(&name)],
    )?
    .l()
}

/// What the clipboard holds as text, if anything, straight away.
pub fn paste() -> Option<String> {
    let read = with_activity(|env, activity| {
        let manager = manager(env, activity)?;
        let clip = env
            .call_method(
                &manager,
                "getPrimaryClip",
                "()Landroid/content/ClipData;",
                &[],
            )?
            .l()?;
        if clip.is_null() {
            return Ok(None);
        }
        let item = env
            .call_method(
                &clip,
                "getItemAt",
                "(I)Landroid/content/ClipData$Item;",
                &[JValue::Int(0)],
            )?
            .l()?;
        // Whatever it holds, as text (an address, say).
        let text = env
            .call_method(
                &item,
                "coerceToText",
                "(Landroid/content/Context;)Ljava/lang/CharSequence;",
                &[JValue::Object(activity)],
            )?
            .l()?;
        let text = env
            .call_method(&text, "toString", "()Ljava/lang/String;", &[])?
            .l()?;
        let text: String = env.get_string(&JString::from(text))?.into();
        Ok(Some(text))
    });
    read.unwrap_or_else(|error| {
        bevy::log::debug!("Nothing to paste: {error}");
        None
    })
}

/// Text asked for by `paste` that has come since: only ever in a browser.
pub fn arrived() -> Option<String> {
    None
}

/// Puts this text on the clipboard; `false` if it couldn't.
pub fn copy_to_clipboard(text: &str) -> bool {
    let copied = with_activity(|env, activity| {
        let manager = manager(env, activity)?;
        let label = env.new_string("Hall of Worlds")?;
        let text = env.new_string(text)?;
        let clip = env
            .call_static_method(
                "android/content/ClipData",
                "newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[JValue::Object(&label), JValue::Object(&text)],
            )?
            .l()?;
        env.call_method(
            &manager,
            "setPrimaryClip",
            "(Landroid/content/ClipData;)V",
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    });
    match copied {
        Ok(()) => true,
        Err(error) => {
            bevy::log::warn!("Can't copy to the clipboard: {error}");
            false
        }
    }
}
