//! Pictures and drop spaces on a crafting panel: an item's picture filling
//! a tool (or the box showing what was made), a drop space's look (the
//! stack in it, or its faint picture), and an empty place in a grid of
//! steps, gold when a step would go there and red when it can't.

use bevy::prelude::*;
use shared::item::{Item, Rotation};

use super::octagon::Octagon;
use super::tool::{GOLD, TOOL};
use crate::dom::{SlotLook, SlotShown, SlotThing, Solid};
use crate::item_art::look_of;
use crate::widgets::{
    GRID_LINE, HoverTip, PICTURE_PIXELS_PER_CELL, REFUSED, item_picture, picture_in_square,
};

/// An empty space's picture, faint in the ink of the bin's.
pub const EMPTY_TINT: Color = Color::srgba(0.24, 0.16, 0.08, 0.55);
/// An empty place in a grid: barely there.
const EMPTY_PLACE: Color = Color::srgba(0.24, 0.16, 0.08, 0.08);

/// An item's picture filling its tool.
pub fn spawn_picture(parent: &mut ChildSpawnerCommands, item: &Item) {
    let Some(look) = look_of(item) else {
        return;
    };
    let filling = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100.0),
        height: percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let pixels = look.longest() as u32 * PICTURE_PIXELS_PER_CELL * 2;
    let node = picture_in_square(&look);
    parent
        .spawn(filling)
        .with_child(item_picture(look, pixels, node, Rotation::None));
}

/// A drop space: the stack in it (with `count` shown), or its faint
/// picture; `aim` gold or red while something held may or may not go in.
pub fn space_shown(
    stack: Option<(&Item, u32)>,
    icon: Handle<Image>,
    aim: Option<bool>,
) -> SlotShown {
    SlotShown {
        look: SlotLook::Worn,
        icon: stack.is_none().then_some(icon),
        icon_tint: EMPTY_TINT,
        thing: stack.map(|(item, count)| SlotThing {
            item: item.clone(),
            count: count as usize,
            faded: false,
            pressable: false,
        }),
        aim,
    }
}

/// An empty place a step may go, a tool's size and shape: gold when a step
/// would go there, red when it can't; `tip` resting on it.
pub fn spawn_place(
    parent: &mut ChildSpawnerCommands,
    (aim, tip): (Option<bool>, &str),
    marks: impl Bundle,
) {
    let (width, colour) = match aim {
        Some(true) => (3.0, GOLD),
        Some(false) => (3.0, REFUSED),
        None => (1.0, GRID_LINE.with_alpha(0.3)),
    };
    let node = Node {
        width: px(TOOL),
        height: px(TOOL),
        align_self: AlignSelf::Center,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let octagon = Octagon {
        width,
        ..Octagon::new(EMPTY_PLACE, colour)
    };
    let tip = HoverTip(tip.to_owned());
    parent.spawn((node, octagon, Solid, tip, marks));
}
