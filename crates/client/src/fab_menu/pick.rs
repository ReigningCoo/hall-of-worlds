//! Using the open menu: pointing at items (their whole wedges), letting go or
//! clicking to pick, a rest on a group opening its submenu, Esc and keys 1 to
//! 0. Everything it uses is taken from the input, so nothing behind the menu
//! sees it.

use bevy::prelude::*;

use super::also_here;
use super::geometry::Zone;
use super::layout::is_group;
use super::state::{Mode, Using};
use crate::common::{FabChosen, FabMenu, FabState, TouchGesture, UiPointer, in_interface};

/// How long the pointer rests on a group item before its submenu opens.
const SUBMENU_REST: f32 = 0.2;

/// How far from where it opened a held press may be let go and leave the
/// menu open, in interface pixels.
const STAY_SLOP: f32 = 10.0;

/// Keys picking the ring's items in order.
const DIGITS: [KeyCode; 10] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];

/// What a frame of using the menu came to.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Stay,
    Close,
    Pick(String),
}

/// Uses the open menu.
#[allow(clippy::too_many_arguments)]
pub fn use_menu(
    time: Res<Time>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    gesture: Res<TouchGesture>,
    (pointer, scale): (Res<UiPointer>, Res<UiScale>),
    mut menu: ResMut<FabMenu>,
    mut using: ResMut<Using>,
    mut chosen: MessageWriter<FabChosen>,
) {
    if !menu.is_open() {
        return;
    }
    let dt = time.delta_secs();
    using.open_for += dt;
    let items = menu.items.clone();
    let holding = using.finger && using.mode == Mode::Held;
    let at = match holding {
        true => {
            if let Some(finger) = gesture.first_finger {
                using.finger_at = in_interface(finger, &scale);
            }
            Some(using.finger_at)
        }
        false => pointer.0,
    };
    let under = at.map(|at| using.under(&items, at));
    follow_pointer(
        &mut using,
        &items,
        under.as_ref().and_then(|u| u.1.clone()),
        dt,
    );
    let mut outcome = Outcome::Stay;
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        outcome = Outcome::Close;
    }
    let keyed = using.keyed_ring(&items);
    for (index, digit) in DIGITS.iter().enumerate() {
        if keys.just_pressed(*digit) {
            keys.clear_just_pressed(*digit);
            if let Some(key) = keyed.get(index) {
                outcome = Outcome::Pick(key.clone());
            }
        }
    }
    let right = mouse.just_pressed(MouseButton::Right);
    let left = mouse.just_pressed(MouseButton::Left);
    mouse.clear_just_pressed(MouseButton::Right);
    mouse.clear_just_pressed(MouseButton::Left);
    match using.mode {
        Mode::Held => {
            let let_go = match using.finger {
                true => gesture.first_finger.is_none(),
                false => !mouse.pressed(MouseButton::Right),
            };
            if let_go {
                outcome = let_go_at(&mut using, under.as_ref(), at);
            }
        }
        Mode::Clicked if right => outcome = Outcome::Close,
        Mode::Clicked if left => {
            outcome = match under.and_then(|u| u.1) {
                Some(key) => Outcome::Pick(key),
                None => Outcome::Close,
            };
        }
        Mode::Clicked => {}
    }
    match outcome {
        Outcome::Stay => {}
        Outcome::Close => close(&mut menu, &mut using),
        Outcome::Pick(key) => pick(&key, &items, &mut menu, &mut using, &mut chosen),
    }
}

/// Follows what the pointer is on: a new item restarts the rest, a rest on a
/// group opens its submenu, and another first-ring item closes it.
fn follow_pointer(
    using: &mut Using,
    items: &[crate::common::FabItem],
    key: Option<String>,
    dt: f32,
) {
    if key == using.hovered {
        using.hovered_for += dt;
    } else {
        using.hovered = key;
        using.hovered_for = 0.0;
    }
    let Some(key) = using.hovered.clone() else {
        return;
    };
    let in_first = items.iter().any(|i| i.key == key && i.group.is_none());
    if in_first && using.submenu.as_deref() != Some(key.as_str()) {
        using.submenu = None;
    }
    if is_group(items, &key) && using.hovered_for >= SUBMENU_REST {
        using.submenu = Some(key);
    }
}

/// A held press or finger let go: where it was pressed (or the centre) leaves
/// the menu open for a click, even if an item is there, as one is when the
/// menu is pushed in from the window's edge; on an item picks it; anywhere
/// else closes it.
fn let_go_at(
    using: &mut Using,
    under: Option<&(Zone, Option<String>)>,
    at: Option<Vec2>,
) -> Outcome {
    let near = at.is_none_or(|at| at.distance(using.point) <= STAY_SLOP);
    let centre = matches!(under, Some((Zone::Centre, _)));
    if near || centre {
        using.mode = Mode::Clicked;
        return Outcome::Stay;
    }
    match under {
        Some((_, Some(key))) => Outcome::Pick(key.clone()),
        _ => Outcome::Close,
    }
}

/// Picks an item: a group opens its submenu, "Also here" switches the menu,
/// one that can't be done stays (its reason in its tooltip), anything else
/// goes to its owner and the menu closes.
fn pick(
    key: &str,
    items: &[crate::common::FabItem],
    menu: &mut FabMenu,
    using: &mut Using,
    chosen: &mut MessageWriter<FabChosen>,
) {
    using.mode = Mode::Clicked;
    if is_group(items, key) {
        using.submenu = Some(key.to_owned());
        return;
    }
    if also_here::switch(key, menu) {
        using.submenu = None;
        using.hovered = None;
        return;
    }
    let Some(item) = items.iter().find(|i| i.key == key) else {
        return;
    };
    if !item.state.can_pick() {
        return;
    }
    if let Some(target) = menu.target().cloned() {
        chosen.write(FabChosen {
            key: key.to_owned(),
            target,
            walk: matches!(item.state, FabState::OutOfReach(_)),
        });
    }
    close(menu, using);
}

/// Closes the menu.
pub fn close(menu: &mut FabMenu, using: &mut Using) {
    menu.open = None;
    menu.items.clear();
    *using = Using::default();
}

#[cfg(test)]
mod tests;
