//! Opening the menu: a right click opens it and leaves it open; a right press
//! held still opens it at the press, for sliding to an item and letting go;
//! a finger held still does the same by touch. A right drag still turns the
//! camera.

use bevy::prelude::*;

use super::state::{Mode, Using};
use super::things::{Under, things_here};
use crate::common::{
    FabMenu, FabOpen, FabOpened, PointedAtMap, PointerPosition, TouchGesture, in_interface,
};
use crate::dom::{HeldObject, Hit};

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
    /// The right button's press, where (window pixels) and for how long.
    mouse: Option<(Vec2, f32)>,
    /// How long the one finger down has been still.
    finger: f32,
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
    under: Under,
    mut pending: ResMut<Pending>,
    (mut menu, mut using): (ResMut<FabMenu>, ResMut<Using>),
    (mut opened, mut pointed): (MessageWriter<FabOpened>, MessageWriter<PointedAtMap>),
) {
    let dt = time.delta_secs();
    // Not on the interface, nor while holding something (a right press
    // turns it).
    let free = hit.target.is_none() && held.thing().is_none() && !menu.is_open();
    if mouse.just_pressed(MouseButton::Right) {
        pending.mouse = pointer.0.filter(|_| free).map(|at| (at, 0.0));
    }
    let mut open_at = None;
    if let Some((at, down_for)) = pending.mouse {
        let moved = pointer.0.is_none_or(|now| now.distance(at) > CLICK_SLOP);
        if moved || menu.is_open() {
            pending.mouse = None;
        } else if mouse.just_released(MouseButton::Right) {
            open_at = Some((at, Mode::Clicked, false));
        } else if down_for + dt >= HOLD_OPENS {
            open_at = Some((at, Mode::Held, false));
        } else {
            pending.mouse = Some((at, down_for + dt));
        }
    }
    match gesture.still_at {
        None => pending.finger = 0.0,
        // While open, a finger resting on it never opens another.
        Some(_) if menu.is_open() => pending.finger = LONG_PRESS,
        Some(at) => {
            let before = pending.finger;
            pending.finger += dt;
            if before < LONG_PRESS && pending.finger >= LONG_PRESS && free {
                open_at = Some((at, Mode::Held, true));
            }
        }
    }
    let Some((at, mode, finger)) = open_at else {
        return;
    };
    pending.mouse = None;
    pending.finger_owned = finger;
    menu.open = Some(FabOpen {
        things: things_here(at, &under),
        chosen: 0,
        fresh: true,
    });
    menu.items.clear();
    *using = Using {
        mode,
        level: under.level(),
        ..Using::opened(in_interface(at, &scale), finger)
    };
    opened.write(FabOpened(at));
    pointed.write(PointedAtMap(at));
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
