//! Presses on a crafting panel, before widgets see them: a mouse press on
//! something of the panel (`S`, the panel's own idea of what is where) is
//! kept, and becomes a drag once the mouse has moved `DRAG_PIXELS` with its
//! button down, or a click when let go where it was; a finger's drag picks
//! up whatever it started on (a tap is a click, as everywhere). Each panel
//! says what a pick-up and a click do. What is dragged is drawn as an
//! ability is on the action bar (`held_tool`).

use bevy::prelude::*;
use shared::ability::{Ability, BarThing};
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::tool::DRAG_PIXELS;
use crate::common::{TouchGesture, UiPointer, in_interface};
use crate::dom::{AbilityThing, Hand, HeldObject, HeldThing, HeldWhat};
use crate::widgets::{AbilityLook, GRID_COLOUR};

/// What a press came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press<S> {
    /// Dragged from `S` by this hand: picked up if it may be (`true`).
    PickUp(S, Hand),
    /// Let go where it was pressed.
    Click(S),
}

/// A mouse press on a panel that may become a drag.
#[derive(Debug)]
pub struct Presser<S> {
    pressed: Option<(S, Vec2)>,
}

impl<S> Default for Presser<S> {
    fn default() -> Self {
        Self { pressed: None }
    }
}

/// What the pointer and fingers are doing.
pub type Pointing<'a> = (&'a UiPointer, &'a TouchGesture, &'a UiScale);

impl<S: Copy> Presser<S> {
    /// Forgets a press (the panel closed).
    pub fn forget(&mut self) {
        self.pressed = None;
    }

    /// Reads this frame's presses: `spot_at` finds what of the panel is at a
    /// point, `free` whether nothing is held already, `locked` whether the
    /// panel takes no presses (a press on it is still swallowed). `act`
    /// does a pick-up or a click, saying whether a pick-up happened.
    pub fn read(
        &mut self,
        mouse: &mut ButtonInput<MouseButton>,
        (pointer, gesture, ui_scale): Pointing,
        spot_at: impl Fn(Vec2) -> Option<S>,
        (free, locked): (bool, bool),
        mut act: impl FnMut(Press<S>) -> bool,
    ) {
        let spot = pointer.0.and_then(&spot_at);
        if mouse.just_pressed(MouseButton::Left) && free && spot.is_some() {
            mouse.clear_just_pressed(MouseButton::Left);
            self.pressed = spot.zip(pointer.0);
        }
        if locked {
            self.pressed = None;
            return;
        }
        if let (Some((spot, start)), Some(at)) = (self.pressed, pointer.0)
            && mouse.pressed(MouseButton::Left)
            && at.distance(start) > DRAG_PIXELS
        {
            self.pressed = None;
            act(Press::PickUp(spot, Hand::Mouse));
            return;
        }
        if free && gesture.drag != Vec2::ZERO {
            let start = in_interface(gesture.drag_start, ui_scale);
            if let Some(spot) = spot_at(start)
                && act(Press::PickUp(spot, Hand::Finger))
            {
                return;
            }
        }
        if free
            && mouse.just_released(MouseButton::Left)
            && let Some((spot, _)) = self.pressed.take()
        {
            act(Press::Click(spot));
        }
    }
}

/// Picks up a tool by `by`: drawn as the item `kind`, or as `icon` with
/// `ability`'s place on the bar when it has none, named `name`.
pub fn pick_up_tool(
    object: &mut HeldObject,
    (name, kind, icon): (&str, Option<ItemKind>, Handle<Image>),
    ability: Ability,
    by: Hand,
) {
    let look = AbilityLook {
        icon: if kind.is_none() { icon } else { default() },
        name: name.to_owned(),
        passive: false,
        usable: true,
        colour: GRID_COLOUR,
        item: kind.map(|kind| Item::new(Id::stand_in(0), kind)),
    };
    let thing = AbilityThing {
        thing: kind.map_or(BarThing::Ability(ability), BarThing::Item),
        look,
    };
    let what = HeldWhat::Ability(thing);
    object.pick_up(HeldThing { what, by }, None);
}

/// Picks up what is in an input box by `by`, drawn as the stack itself
/// (it stays carried: a drop only moves it between boxes, `inputs`).
pub fn pick_up_input(object: &mut HeldObject, item: &Item, ability: Ability, by: Hand) {
    let look = AbilityLook {
        icon: default(),
        name: String::new(),
        passive: false,
        usable: true,
        colour: GRID_COLOUR,
        item: Some(item.clone()),
    };
    let thing = AbilityThing {
        thing: BarThing::Ability(ability),
        look,
    };
    let what = HeldWhat::Ability(thing);
    object.pick_up(HeldThing { what, by }, None);
}
