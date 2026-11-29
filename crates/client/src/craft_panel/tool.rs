//! A tool on a crafting panel (an apparatus, a kitchen tool, a where or an
//! effect): one size for every panel, an octagon (owner, 2026-11-28) or, for
//! the Magic panel's effects, a square (owner, 2026-11-29: only wheres are
//! octagons there), its icon or its item's picture on its colour. A locked
//! one (not learnt, not unlocked) is pale, and its owner neither lets it be
//! clicked nor dragged; one wrong where it is has a red edge, and one with
//! an edge of its own (`ToolEdge`: the quality of the tool used, red when
//! there is none) has that. A step of two rows is a tool stretched over
//! both (`spawn_step`).

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::octagon::{EDGE_WIDTH, Octagon};
use super::picture::spawn_picture;
use crate::dom::Solid;
use crate::widgets::{HoverTip, ITEM_EDGE, ToolEdge};

/// Every tool's size, along the top and in the steps, in interface pixels.
pub const TOOL: f32 = 56.0;
/// The gap between two rows a step joins, so it reaches the second row's.
pub const ROW_GAP: f32 = 8.0;
/// Room inside a tool's edge, round its icon.
const INSET: f32 = 6.0;
/// Gold: where something dragged would go.
pub const GOLD: Color = Color::srgb(0.85, 0.65, 0.13);
/// Red: something wrong where it is.
pub const WRONG: Color = Color::srgb(0.8, 0.1, 0.1);
/// How far the mouse moves with its button down before a press is a drag.
pub const DRAG_PIXELS: f32 = 6.0;
/// A locked tool's fill: its colour washed towards the parchment.
const PALE: f32 = 0.7;
const PARCHMENT: Color = Color::srgb(0.94, 0.88, 0.75);
const PALE_ICON: Color = Color::srgba(1.0, 1.0, 1.0, 0.45);
/// Over a locked tool's item picture: the parchment, most of the way.
const PALE_OVER: Color = Color::srgba(0.94, 0.88, 0.75, 0.65);

/// How a tool looks.
#[derive(Clone, Debug, Default)]
pub struct ToolLook {
    pub icon: Handle<Image>,
    /// The icon's colour, when not white (dark ink on a pale tool).
    pub icon_tint: Option<Color>,
    /// An item drawn instead of the icon (an apparatus, a pan).
    pub item: Option<ItemKind>,
    pub colour: Color,
    /// Its name and what it does, resting on it.
    pub tip: String,
    pub locked: bool,
    pub shape: ToolShape,
    /// Its edge, when not the usual thin dark one.
    pub edge: Option<ToolEdge>,
}

/// A tool's outline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolShape {
    #[default]
    Octagon,
    /// A square with rounded corners, as an active ability is drawn.
    Square,
}

/// How round a square tool's corners are.
const CORNER: f32 = 6.0;

/// A tool in its shape carrying `marks` (its owner's components and id),
/// the edge red when `wrong`.
pub fn spawn_tool(
    parent: &mut ChildSpawnerCommands,
    look: ToolLook,
    wrong: bool,
    marks: impl Bundle,
) {
    spawn_step(parent, (look, 1), wrong, marks, |_| {});
}

/// A tool `rows` rows tall (a step joining two rows is 2), with whatever
/// `inside` adds over its picture (a running process's wash and fill).
pub fn spawn_step(
    parent: &mut ChildSpawnerCommands,
    (look, rows): (ToolLook, u8),
    wrong: bool,
    marks: impl Bundle,
    inside: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let rows = f32::from(rows.max(1));
    let node = Node {
        width: px(TOOL),
        height: px(TOOL * rows + ROW_GAP * (rows - 1.0)),
        padding: UiRect::all(px(INSET)),
        align_self: AlignSelf::Center,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let (fill, tint) = match look.locked {
        false => (look.colour, look.icon_tint.unwrap_or(Color::WHITE)),
        true => (look.colour.mix(&PARCHMENT, PALE), PALE_ICON),
    };
    let edge = match (wrong, look.edge) {
        (true, _) => ToolEdge {
            width: EDGE_WIDTH,
            colour: WRONG,
        },
        (false, Some(edge)) => edge,
        (false, None) => ToolEdge {
            width: EDGE_WIDTH,
            colour: ITEM_EDGE,
        },
    };
    let mut tool = parent.spawn((HoverTip(look.tip), Solid));
    match look.shape {
        ToolShape::Octagon => {
            let octagon = Octagon {
                width: edge.width,
                ..Octagon::new(fill, edge.colour)
            };
            tool.insert((node, octagon))
        }
        ToolShape::Square => {
            let node = Node {
                border: UiRect::all(px(edge.width)),
                border_radius: BorderRadius::all(px(CORNER)),
                ..node
            };
            tool.insert((node, BackgroundColor(fill), BorderColor::from(edge.colour)))
        }
    };
    let (item, locked, shape) = (look.item, look.locked, look.shape);
    tool.insert(marks).with_children(|within| {
        match item {
            Some(kind) => spawn_picture(within, &Item::new(Id::stand_in(0), kind)),
            // No picture at all (a step being dragged away).
            None if look.icon == Handle::default() => {}
            None => {
                let filling = Node {
                    width: percent(100),
                    aspect_ratio: Some(1.0),
                    ..default()
                };
                within.spawn((filling, ImageNode::new(look.icon).with_color(tint)));
            }
        }
        if locked && item.is_some() {
            spawn_over(within, shape, PALE_OVER);
        }
        inside(within);
    });
}

/// A layer the tool's shape over its picture, in `colour`.
pub(super) fn spawn_over(parent: &mut ChildSpawnerCommands, shape: ToolShape, colour: Color) {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    match shape {
        ToolShape::Octagon => parent.spawn((node, Octagon::new(colour, Color::NONE))),
        ToolShape::Square => parent.spawn((
            Node {
                border_radius: BorderRadius::all(px(CORNER)),
                ..node
            },
            BackgroundColor(colour),
        )),
    };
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
