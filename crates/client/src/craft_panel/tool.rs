//! A tool on a crafting panel (an apparatus, a kitchen tool, a where or an
//! effect): an octagon of one size for every panel (owner, 2026-11-28), its
//! icon on its colour. A locked one (not learnt, not unlocked) is pale, and
//! its owner neither lets it be clicked nor dragged; one wrong where it is
//! has a red edge.

use bevy::prelude::*;

use super::octagon::Octagon;
use crate::dom::Solid;
use crate::widgets::{HoverTip, ITEM_EDGE};

/// Every tool's size, along the top and in the steps, in interface pixels.
pub const TOOL: f32 = 56.0;
/// Room inside a tool's edge, round its icon.
const INSET: f32 = 6.0;
/// Gold: where something dragged would go.
const GOLD: Color = Color::srgb(0.85, 0.65, 0.13);
/// Red: something wrong where it is.
pub const WRONG: Color = Color::srgb(0.8, 0.1, 0.1);
/// How far the mouse moves with its button down before a press is a drag.
pub const DRAG_PIXELS: f32 = 6.0;
/// A locked tool's fill: its colour washed towards the parchment.
const PALE: f32 = 0.7;
const PARCHMENT: Color = Color::srgb(0.94, 0.88, 0.75);
const PALE_ICON: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);

/// How a tool looks.
#[derive(Clone, Debug)]
pub struct ToolLook {
    pub icon: Handle<Image>,
    pub colour: Color,
    /// Its name and what it does, resting on it.
    pub tip: String,
    pub locked: bool,
}

/// A tool as an octagon carrying `marks` (its owner's components and id),
/// the edge red when `wrong`.
pub fn spawn_tool(
    parent: &mut ChildSpawnerCommands,
    look: ToolLook,
    wrong: bool,
    marks: impl Bundle,
) {
    let node = Node {
        width: px(TOOL),
        height: px(TOOL),
        padding: UiRect::all(px(INSET)),
        ..default()
    };
    let (fill, tint) = match look.locked {
        false => (look.colour, Color::WHITE),
        true => (look.colour.mix(&PARCHMENT, PALE), PALE_ICON),
    };
    let edge = if wrong { WRONG } else { ITEM_EDGE };
    let filling = Node {
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let image = ImageNode::new(look.icon).with_color(tint);
    parent
        .spawn((node, Octagon { fill, edge }, HoverTip(look.tip), Solid))
        .insert(marks)
        .with_child((filling, image));
}

/// Where something dragged would go: a gold bar as tall as a tool and a
/// little more.
pub fn spawn_insert_mark(parent: &mut ChildSpawnerCommands) {
    let node = Node {
        width: px(4.0),
        height: px(TOOL + 12.0),
        align_self: AlignSelf::Center,
        ..default()
    };
    parent.spawn((node, BackgroundColor(GOLD)));
}
