//! Sound hooks for surfaces: a moving panel or a dialog coming into view is
//! `ui.panel.open`, going out of view (hidden, its layer hidden by its
//! owner, or gone with its document) `ui.panel.close`. `sfx` plays whatever
//! the banks have for them.

use std::collections::HashMap;

use bevy::prelude::*;

use super::parts::{Control, Element};
use super::tag::Tag;
use crate::common::SoundCue;

/// Whether an element is a surface whose coming and going sounds.
fn sounds(element: &Element) -> bool {
    match element.tag {
        Tag::Dialog => true,
        Tag::Panel => element.attrs.has("moveable"),
        _ => false,
    }
}

/// Sends a cue as each moving panel or dialog comes into view or goes out
/// of it, after visibility is worked out (`PostUpdate`). `shown` is whether
/// each was in view last time; the first sight of one counts as coming into
/// view only if it is.
pub(super) fn surface_cues(
    surfaces: Query<(Entity, &Element, &Control)>,
    widgets: Query<(&InheritedVisibility, &Node)>,
    mut shown: Local<HashMap<Entity, bool>>,
    mut cues: MessageWriter<SoundCue>,
) {
    let mut opened = false;
    let mut closed = false;
    let mut seen = Vec::new();
    for (entity, element, Control(widget)) in &surfaces {
        if !sounds(element) {
            continue;
        }
        let now = widgets
            .get(*widget)
            .is_ok_and(|(visible, node)| visible.get() && node.display != Display::None);
        seen.push(entity);
        match (shown.insert(entity, now).unwrap_or(false), now) {
            (false, true) => opened = true,
            (true, false) => closed = true,
            _ => {}
        }
    }
    shown.retain(|entity, showing| {
        let kept = seen.contains(entity);
        closed |= !kept && *showing;
        kept
    });
    // One of each a frame, however many surfaces changed together.
    if opened {
        cues.write(SoundCue::plain("ui.panel.open"));
    }
    if closed {
        cues.write(SoundCue::plain("ui.panel.close"));
    }
}
