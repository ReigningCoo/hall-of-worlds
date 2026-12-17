//! Opening the menu: a right click opens it and leaves it open; a right press
//! held still opens it at the press, for sliding to an item and letting go;
//! a finger held still does the same by touch. A right drag still turns the
//! camera. On an item drawn in the interface it opens about that item alone
//! (`item.rs`); anywhere else on the interface, not at all.

use bevy::prelude::*;

use super::item::{DrawnItems, ItemThere, item_target};
use super::state::{Mode, Using};
use super::things::{Under, things_here};
use crate::common::{
    FabMenu, FabOpen, FabOpened, PointedAtMap, PointerPosition, TouchGesture, in_interface,
};
use crate::dom::{Finder, HeldObject, Hit};

/// How far the pointer may move with the right button down for it still to
/// open the menu rather than turn the camera, in pixels.
const CLICK_SLOP: f32 = 5.0;

/// How long a right press held still opens the menu at the press, in seconds.
const HOLD_OPENS: f32 = 0.25;

/// How long a finger held still opens it, in seconds.
const LONG_PRESS: f32 = 0.5;

/// Presses that may yet open the menu.
#[derive(Resource, Default)]
pub struct Pending {
    /// The right button's press, where (window pixels), for how long and
    /// the item it is on, if any.
    mouse: Option<(Vec2, f32, Option<ItemThere>)>,
    /// How long the one finger down has been still.
    finger: f32,
    /// Whether the right button was down last frame: the interface takes a
    /// right press's `just_pressed` on its elements, items in text among them.
    right_was_down: bool,
    /// The finger down opened the menu: the tap its lifting makes is no tap
    /// on the map (`eat_tap`).
    pub finger_owned: bool,
}

/// Opens the menu from a right click or press held, or a long press.
#[allow(clippy::too_many_arguments)]
pub fn open_menu(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    pointer: Res<PointerPosition>,
    gesture: Res<TouchGesture>,
    (hit, held, scale): (Res<Hit>, Res<HeldObject>, Res<UiScale>),
    (under, items, finder): (Under, DrawnItems, Finder),
    mut pending: ResMut<Pending>,
    (mut menu, mut using): (ResMut<FabMenu>, ResMut<Using>),
    (mut opened, mut pointed): (MessageWriter<FabOpened>, MessageWriter<PointedAtMap>),
) {
    let dt = time.delta_secs();
    // Not while holding something (a right press turns it); on the
    // interface only on an item.
    let ready = held.thing().is_none() && !menu.is_open();
    let free =
        |on: Option<Entity>, item: &Option<ItemThere>| ready && (on.is_none() || item.is_some());
    let right_down = mouse.pressed(MouseButton::Right);
    let right_pressed = right_down && !pending.right_was_down;
    pending.right_was_down = right_down;
    if right_pressed {
        let item = items.at(&hit.chain);
        let at = pointer.0.filter(|_| free(hit.target, &item));
        pending.mouse = at.map(|at| (at, 0.0, item));
    }
    let mut open_at = None;
    if let Some((at, down_for, item)) = pending.mouse.take() {
        let moved = pointer.0.is_none_or(|now| now.distance(at) > CLICK_SLOP);
        if moved || menu.is_open() {
            // Dropped: a drag turning the camera, or the menu open already.
        } else if mouse.just_released(MouseButton::Right) {
            open_at = Some((at, Mode::Clicked, false, item));
        } else if down_for + dt >= HOLD_OPENS {
            open_at = Some((at, Mode::Held, false, item));
        } else {
            pending.mouse = Some((at, down_for + dt, item));
        }
    }
    match gesture.still_at {
        None => pending.finger = 0.0,
        // While open, a finger resting on it never opens another.
        Some(_) if menu.is_open() => pending.finger = LONG_PRESS,
        Some(at) => {
            let before = pending.finger;
            pending.finger += dt;
            if before < LONG_PRESS && pending.finger >= LONG_PRESS {
                let chain = finder.chain_at(in_interface(at, &scale));
                let item = items.at(&chain);
                if free(chain.first().copied(), &item) {
                    open_at = Some((at, Mode::Held, true, item));
                }
            }
        }
    }
    let Some((at, mode, finger, item)) = open_at else {
        return;
    };
    pending.mouse = None;
    pending.finger_owned = finger;
    let about_item = item.is_some();
    let things = match item {
        Some(item) => vec![item_target(item, at)],
        None => things_here(at, &under),
    };
    menu.open = Some(FabOpen {
        things,
        chosen: 0,
        fresh: true,
    });
    menu.items.clear();
    *using = Using {
        mode,
        level: under.level(),
        ..Using::opened(in_interface(at, &scale), finger)
    };
    // An item is nothing on the map: no target, no place pointed at.
    if !about_item {
        opened.write(FabOpened(at));
        pointed.write(PointedAtMap(at));
    }
}

/// Lifting the finger that opened the menu isn't a tap on the map, whatever
/// the menu did with it. Runs after the menu has used it.
pub fn eat_tap(
    gesture: Res<TouchGesture>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut pending: ResMut<Pending>,
) {
    if !pending.finger_owned {
        return;
    }
    if gesture.tap {
        mouse.clear_just_pressed(MouseButton::Left);
    }
    if gesture.first_finger.is_none() {
        pending.finger_owned = false;
    }
}
