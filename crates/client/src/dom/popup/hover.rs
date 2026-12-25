//! A `hover` popup: about something the pointer rests on (an item), it stays
//! while the pointer is on that or on the popup, and closes a moment after it
//! has left both, with no click. Its owner says each frame that the pointer is
//! on what it is about (`KeptOpen`). Locked by its padlock, it stays as any
//! locked popup does. Once a finger is lifted there is no pointer at all, and
//! it stays until a press elsewhere, so a finger held on an item opens one to
//! read. A mouse gone out of the window has left it, as anywhere else.

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::Popup;
use crate::common::{TouchGesture, UiPointer};
use crate::dom::controls::{UiEvent, UiValue};
use crate::widgets::{UiId, logical_rect};

/// How long a hover popup waits, after the pointer has left it and what it is
/// about, before closing: time to cross the gap between them.
pub(super) const GRACE: f32 = 0.3;

/// The `hover` popups whose subject the pointer is on: their owners add their
/// ids each frame (in `Update` or `PostUpdate`), and the popups read and
/// empty it (`PreUpdate`).
#[derive(Resource, Default, Debug)]
pub struct KeptOpen(pub Vec<UiId>);

/// On a hover popup's box: when the pointer was last on it or its subject, by
/// the real clock.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct LastKept(pub(super) f32);

/// Whether the pointer was a finger when last there was one, and where it was.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::dom) struct ByFinger(pub(super) bool, pub(super) Option<Vec2>);

impl ByFinger {
    /// Whether a finger pointed last and has been lifted: there is no pointer.
    pub(super) fn lifted(&self, pointer: &UiPointer) -> bool {
        pointer.0.is_none() && self.0
    }
}

/// Notes whether a finger or the mouse is pointing (`PreUpdate`, once the
/// pointer is read).
pub(super) fn note_finger(
    pointer: Res<UiPointer>,
    gesture: Res<TouchGesture>,
    mut by_finger: ResMut<ByFinger>,
) {
    if pointer.0.is_none() {
        return;
    }
    let finger = gesture.first_finger.is_some() || gesture.tap;
    // A tap's place is pointed at a while after it: only the mouse moves with
    // no finger down.
    let still = by_finger.1 == pointer.0;
    let finger = finger || (still && by_finger.0);
    by_finger.set_if_neq(ByFinger(finger, pointer.0));
}

type HoverBox<'a> = (
    Entity,
    &'a Popup,
    &'a UiId,
    &'a Node,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    Option<&'a LastKept>,
);

/// Closes each unlocked hover popup once the pointer has been off it and its
/// subject for `GRACE`.
pub(super) fn close_hovers(
    popups: Query<HoverBox>,
    mut kept: ResMut<KeptOpen>,
    (pointer, by_finger): (Res<UiPointer>, Res<ByFinger>),
    time: Res<Time<Real>>,
    mut events: MessageWriter<UiEvent>,
    mut commands: Commands,
) {
    let kept = std::mem::take(&mut kept.0);
    let now = time.elapsed_secs();
    for (entity, popup, id, node, computed, transform, last) in &popups {
        if !popup.hover || popup.locked || node.display == Display::None {
            continue;
        }
        let (corner, size) = logical_rect(computed, transform);
        let on_it = pointer
            .0
            .is_some_and(|at| Rect::from_corners(corner, corner + size).contains(at));
        // A finger lifted: it waits for a press elsewhere.
        let stays = by_finger.lifted(&pointer) || on_it || kept.contains(id);
        match last {
            Some(LastKept(since)) if !stays && now - since > GRACE => {
                events.write(UiEvent {
                    id: *id,
                    value: UiValue::Closed,
                });
            }
            Some(_) if !stays => {}
            // (Newly shown counts as kept.)
            _ => {
                commands.entity(entity).try_insert(LastKept(now));
            }
        }
    }
}
