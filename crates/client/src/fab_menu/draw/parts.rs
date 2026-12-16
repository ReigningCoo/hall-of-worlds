//! The menu's pieces as UI nodes, from `Shown`.

use bevy::prelude::*;

use super::super::geometry::BUTTON;
use super::super::shown::{Button, Shown, Tip};
use crate::common::{FabIcon, NO_QUALITY_NAME};
use crate::dom::Pictures;
use crate::widgets::{INK, ITEM_EDGE, PARCHMENT, RAISED_BACKGROUND, TextSize};

/// The theme's colours for what isn't a widget of its own.
const HOVER_EDGE: Color = Color::srgb(0.7, 0.4, 0.1);
const GREY_BACKGROUND: Color = Color::srgb(0.62, 0.59, 0.53);
const GREY_ICON: Color = Color::srgb(0.42, 0.4, 0.37);
const DARK: Color = Color::srgb(0.13, 0.1, 0.08);
/// How see-through the first ring is behind an open submenu.
const FADED: f32 = 0.6;
const ICON: f32 = 32.0;
const LABEL_ROOM: f32 = 240.0;

/// The node the ring is placed round (no size, at the menu's centre), which
/// grows in.
#[derive(Component)]
pub struct Hub;

/// Spawns every piece into the layer.
pub fn spawn(
    layer: &mut ChildSpawnerCommands,
    shown: &Shown,
    scale: Vec2,
    assets: &AssetServer,
    pictures: &Pictures,
) {
    if let Some(point) = shown.point {
        spawn_line(layer, shown.centre, point);
    }
    let hub = Node {
        position_type: PositionType::Absolute,
        left: px(shown.centre.x),
        top: px(shown.centre.y),
        width: px(0),
        height: px(0),
        ..default()
    };
    let turn = UiTransform::from_scale(scale);
    layer.spawn((hub, turn, Hub)).with_children(|hub| {
        for button in &shown.buttons {
            spawn_button(hub, button, button.at - shown.centre, assets, pictures);
        }
        spawn_label(hub, &shown.label);
        if let Some(tip) = &shown.tip {
            spawn_tip(hub, tip, tip.at - shown.centre);
        }
    });
}

/// A thin line from the menu back to where it was opened, and a ring there.
fn spawn_line(layer: &mut ChildSpawnerCommands, from: Vec2, to: Vec2) {
    let colour = Color::srgb_u8(PARCHMENT[0], PARCHMENT[1], PARCHMENT[2]);
    let (middle, length) = ((from + to) / 2.0, from.distance(to));
    let d = to - from;
    let line = Node {
        position_type: PositionType::Absolute,
        left: px(middle.x - length / 2.0),
        top: px(middle.y - 1.0),
        width: px(length),
        height: px(2.0),
        ..default()
    };
    let turn = UiTransform::from_rotation(Rot2::radians(d.y.atan2(d.x)));
    layer.spawn((line, turn, BackgroundColor(colour)));
    let ring = Node {
        position_type: PositionType::Absolute,
        left: px(to.x - 6.0),
        top: px(to.y - 6.0),
        width: px(12.0),
        height: px(12.0),
        border: UiRect::all(px(2.0)),
        border_radius: BorderRadius::MAX,
        ..default()
    };
    layer.spawn((ring, BorderColor::all(colour)));
}

/// One round button, its middle `offset` from the centre.
fn spawn_button(
    hub: &mut ChildSpawnerCommands,
    button: &Button,
    offset: Vec2,
    assets: &AssetServer,
    pictures: &Pictures,
) {
    let alpha = if button.faded { FADED } else { 1.0 };
    let (fill, tint) = match button.grey {
        true => (GREY_BACKGROUND, GREY_ICON),
        false => (RAISED_BACKGROUND, INK),
    };
    let (edge, width) = match button.hovered {
        true => (HOVER_EDGE, 4.0),
        false => (ITEM_EDGE, 2.0),
    };
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(offset.x - BUTTON / 2.0),
        top: px(offset.y - BUTTON / 2.0),
        width: px(BUTTON),
        height: px(BUTTON),
        border: UiRect::all(px(width)),
        border_radius: BorderRadius::MAX,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    };
    let colours = (
        BackgroundColor(fill.with_alpha(alpha)),
        BorderColor::all(edge.with_alpha(alpha)),
    );
    let (picture, tint) = match &button.icon {
        FabIcon::Icon(name) => (Some(assets.load(format!("icons/{name}.png"))), tint),
        FabIcon::Picture(name) => (pictures.get(name), Color::WHITE),
    };
    if let Some(angle) = button.opens {
        // In the button's own fill, which stands out on dark ground better
        // than its edge; orange like the edge while pointed at.
        let colour = if button.hovered { HOVER_EDGE } else { fill };
        super::opens::spawn_opens(hub, offset, angle, colour.with_alpha(alpha));
    }
    hub.spawn((node, colours)).with_children(|inside| {
        if let Some(picture) = picture {
            let size = Node {
                width: px(ICON),
                height: px(ICON),
                ..default()
            };
            inside.spawn((
                size,
                ImageNode::new(picture).with_color(tint.with_alpha(alpha)),
            ));
        }
    });
}

/// Dark words in a box: the label and the tooltip.
fn words_box(words: &str) -> impl Bundle {
    let node = Node {
        padding: UiRect::axes(px(8.0), px(4.0)),
        ..default()
    };
    let text = (
        Text::new(words),
        TextSize::Medium.font(),
        TextColor(NO_QUALITY_NAME),
    );
    (node, BackgroundColor(DARK), children![text])
}

/// The centre's label, centred on it.
fn spawn_label(hub: &mut ChildSpawnerCommands, label: &str) {
    let room = Node {
        position_type: PositionType::Absolute,
        left: px(-LABEL_ROOM / 2.0),
        top: px(-14.0),
        width: px(LABEL_ROOM),
        justify_content: JustifyContent::Center,
        ..default()
    };
    hub.spawn(room).with_children(|room| {
        room.spawn(words_box(label));
    });
}

/// The tooltip beside an item, its near side at `offset`.
fn spawn_tip(hub: &mut ChildSpawnerCommands, tip: &Tip, offset: Vec2) {
    let mut node = Node {
        position_type: PositionType::Absolute,
        top: px(offset.y - 14.0),
        ..default()
    };
    match tip.rightwards {
        true => node.left = px(offset.x),
        false => node.right = px(-offset.x),
    }
    hub.spawn(node).with_children(|room| {
        room.spawn(words_box(&tip.words));
    });
}
