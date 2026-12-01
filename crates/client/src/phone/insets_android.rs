//! Android's safe area: the display cutout (the game draws round it, as
//! `MainActivity` asks for) and any system bars showing (swiped back while
//! the game is full screen), from the window's insets.

use std::time::Duration;

use bevy::prelude::*;
use jni::JNIEnv;
use jni::objects::{JObject, JValue};

use super::SafeArea;
use super::java::with_activity;

/// How often the insets are read again: they change only when the screen
/// turns, or bars are swiped in and go again.
const EVERY: Duration = Duration::from_secs(1);

pub(super) fn read_insets(
    mut area: ResMut<SafeArea>,
    time: Res<Time<Real>>,
    mut last: Local<Option<Duration>>,
) {
    let now = time.elapsed();
    if last.is_some_and(|last| now < last + EVERY) {
        return;
    }
    *last = Some(now);
    match with_activity(insets) {
        Ok(Some(read)) => {
            area.set_if_neq(read);
        }
        // Not laid out yet.
        Ok(None) => {}
        Err(error) => debug!("Can't read the screen's insets: {error}"),
    }
}

/// The insets of the activity's window, in physical pixels; none until it is
/// laid out.
fn insets(env: &mut JNIEnv, activity: &JObject) -> jni::errors::Result<Option<SafeArea>> {
    let window = env
        .call_method(activity, "getWindow", "()Landroid/view/Window;", &[])?
        .l()?;
    let decor = env
        .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?
        .l()?;
    let root = env
        .call_method(
            &decor,
            "getRootWindowInsets",
            "()Landroid/view/WindowInsets;",
            &[],
        )?
        .l()?;
    if root.is_null() {
        return Ok(None);
    }
    let types = "android/view/WindowInsets$Type";
    let bars = env
        .call_static_method(types, "systemBars", "()I", &[])?
        .i()?;
    let cutout = env
        .call_static_method(types, "displayCutout", "()I", &[])?
        .i()?;
    let insets = env
        .call_method(
            &root,
            "getInsets",
            "(I)Landroid/graphics/Insets;",
            &[JValue::Int(bars | cutout)],
        )?
        .l()?;
    let mut side = |name: &str| -> jni::errors::Result<f32> {
        Ok(env.get_field(&insets, name, "I")?.i()? as f32)
    };
    Ok(Some(SafeArea {
        left: side("left")?,
        top: side("top")?,
        right: side("right")?,
        bottom: side("bottom")?,
    }))
}
