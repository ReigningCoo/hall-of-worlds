//! Android: an Intent to view the page, which opens the player's browser (or
//! asks which), started from the game's activity.

use jni::objects::JValue;

use crate::phone::java::with_activity;

pub(super) fn open(url: &str) -> Result<(), String> {
    with_activity(|env, activity| {
        let url = env.new_string(url)?;
        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[JValue::Object(&url)],
            )?
            .l()?;
        let view = env
            .get_static_field(
                "android/content/Intent",
                "ACTION_VIEW",
                "Ljava/lang/String;",
            )?
            .l()?;
        let intent = env.new_object(
            "android/content/Intent",
            "(Ljava/lang/String;Landroid/net/Uri;)V",
            &[JValue::Object(&view), JValue::Object(&uri)],
        )?;
        env.call_method(
            activity,
            "startActivity",
            "(Landroid/content/Intent;)V",
            &[JValue::Object(&intent)],
        )?;
        Ok(())
    })
    .map_err(|error| format!("can't open the browser: {error}"))
}
