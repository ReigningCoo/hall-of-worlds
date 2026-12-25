//! `popup`: a dark box in front of the panels, at a place, for a choice to
//! make or for more about something. It closes by itself on a press anywhere
//! else, unless the padlock at its top right is locked: then it stays, as a
//! box of details to keep open, and can be dragged by its top (`drag`). Esc
//! closes it either way, and goes no further unless the popup was only there
//! while the pointer rests on something. Closing is told by its id
//! (`UiValue::Closed`); its owner then despawns its document. A `hover` one
//! also closes once the pointer has left both it and what it is about
//! (`hover`).

mod drag;
mod hover;

pub use hover::KeptOpen;

use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;

use super::DomInput;
use super::controls::{UiEvent, UiValue};
use crate::common::{PointerSystems, UiPointer};
use crate::widgets::{
    ButtonPressed, HELD_ITEM_Z, HoverTip, Pressable, ShownLayers, UiId, logical_rect, tooltip_box,
};

/// How big the padlock is, and how far in from the corner.
const LOCK: f32 = 16.0;
const LOCK_INSET: f32 = 2.0;
const OPEN_ICON: &str = "icons/delapouite/padlock-open.png";
const LOCKED_ICON: &str = "icons/delapouite/plain-padlock.png";

/// When popups close by themselves (`PreUpdate`, before the widgets take
/// presses and the menus see Esc). An owner's system reading that one closed
/// goes `.after` this.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClosePopups;

/// On a popup's box: whether it is locked open, and whether it is about
/// what the pointer rests on (`hover`), closing when the pointer goes.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Popup {
    pub locked: bool,
    pub hover: bool,
}

/// How far in front of its layer's darkening a popup with a `depth` is: in front
/// of the layer's own document (one above it), behind the next layer.
const OVER_LAYER: i32 = 5;

/// On a popup's padlock: the popup it locks.
#[derive(Component, Clone, Copy)]
pub(super) struct PopupLock(Entity);

/// A popup's box, with its padlock: in front of the panels (or, with a
/// `depth`, of that full-screen layer, as one opened over it), taking presses,
/// and placed by `follow_surfaces` as its element's `left` and `top` say.
pub(super) fn spawn_popup(
    commands: &mut Commands,
    assets: &AssetServer,
    hover: bool,
    depth: Option<i32>,
) -> Entity {
    let node = Node {
        position_type: PositionType::Absolute,
        ..default()
    };
    let front = GlobalZIndex(depth.map_or(HELD_ITEM_Z - 1, |depth| {
        crate::widgets::layer_z(depth) + OVER_LAYER
    }));
    let popup = commands
        .spawn((
            Popup {
                locked: false,
                hover,
            },
            tooltip_box(node),
            front,
        ))
        .id();
    commands.entity(popup).insert(super::Opaque);
    let corner = Node {
        position_type: PositionType::Absolute,
        top: px(LOCK_INSET),
        right: px(LOCK_INSET),
        width: px(LOCK),
        height: px(LOCK),
        ..default()
    };
    let lock = (
        PopupLock(popup),
        Pressable,
        ImageNode::new(assets.load(OPEN_ICON)),
        HoverTip("Keep this open".to_string()),
    );
    commands.spawn((lock, corner, ChildOf(popup)));
    popup
}

/// A press on a padlock locks its popup open, or lets it close again.
pub(super) fn press_locks(
    mut pressed: MessageReader<ButtonPressed>,
    locks: Query<&PopupLock>,
    mut popups: Query<&mut Popup>,
) {
    for press in pressed.read() {
        let Ok(PopupLock(popup)) = locks.get(press.0) else {
            continue;
        };
        if let Ok(mut popup) = popups.get_mut(*popup) {
            popup.locked = !popup.locked;
        }
    }
}

/// Each padlock shows whether its popup is locked, however it came to be
/// (its press, or an owner locking it: `item_popup`'s Examine).
pub(super) fn show_locks(
    mut locks: Query<(&PopupLock, &mut ImageNode, &mut HoverTip)>,
    popups: Query<&Popup, Changed<Popup>>,
    assets: Res<AssetServer>,
) {
    for (PopupLock(popup), mut image, mut tip) in &mut locks {
        let Ok(popup) = popups.get(*popup) else {
            continue;
        };
        let (icon, words) = match popup.locked {
            true => (LOCKED_ICON, "Let this close"),
            false => (OPEN_ICON, "Keep this open"),
        };
        image.image = assets.load(icon);
        tip.0 = words.to_string();
    }
}

/// What `close_popups` needs of a popup.
type OpenPopup<'a> = (
    &'a Popup,
    &'a UiId,
    &'a Node,
    &'a ComputedNode,
    &'a UiGlobalTransform,
    &'a GlobalZIndex,
);

/// Closes every popup on Esc, but those under a full-screen layer (the layer
/// has Esc then: it is what is on top), and each that isn't locked on a press anywhere
/// but on it. One only there while the pointer rests on something leaves Esc
/// to what is behind it: it would open again, and take the next Esc too.
pub(super) fn close_popups(
    popups: Query<OpenPopup>,
    layers: ShownLayers,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    (pointer, by_finger): (Res<UiPointer>, Res<hover::ByFinger>),
    mut events: MessageWriter<UiEvent>,
) {
    let open = popups
        .iter()
        .filter(|(_, _, node, ..)| node.display != Display::None);
    let open: Vec<_> = open.collect();
    if open.is_empty() {
        return;
    }
    let on_top = |z: &GlobalZIndex| !layers.cover(z.0);
    let escaped = keys.just_pressed(KeyCode::Escape);
    let lifted = by_finger.lifted(&pointer);
    let takes = |popup: &Popup| popup.locked || !popup.hover || lifted;
    if escaped && (open.iter()).any(|(popup, .., z)| on_top(z) && takes(popup)) {
        // So the menus and the panels behind don't see it.
        keys.clear_just_pressed(KeyCode::Escape);
    }
    let pressed = mouse.just_pressed(MouseButton::Left);
    for (popup, id, _, node, transform, z) in open {
        let (corner, size) = logical_rect(node, transform);
        let on_it = pointer
            .0
            .is_some_and(|at| Rect::from_corners(corner, corner + size).contains(at));
        // Locked, it stays through presses elsewhere: only Esc closes it.
        if (escaped && on_top(z)) || (pressed && !on_it && !popup.locked) {
            let value = UiValue::Closed;
            events.write(UiEvent { id: *id, value });
        }
    }
}

pub(super) fn add(app: &mut App) {
    app.configure_sets(
        PreUpdate,
        ClosePopups.after(PointerSystems).before(DomInput::Presses),
    )
    // A press that takes hold of a popup isn't one elsewhere.
    .add_systems(
        PreUpdate,
        (
            hover::note_finger,
            drag::drag_popups,
            close_popups,
            hover::close_hovers,
        )
            .chain()
            .in_set(ClosePopups),
    )
    .init_resource::<KeptOpen>()
    .init_resource::<hover::ByFinger>()
    .add_systems(Update, (press_locks, show_locks).chain());
}

#[cfg(test)]
mod tests;
