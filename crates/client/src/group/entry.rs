//! One entry down the left (`entries.rs`): its picture on the left, its
//! name, Health and Mana bars and effects beside it, on a dark box a click or
//! tap targets it by. A companion's is smaller.

use bevy::prelude::*;
use shared::id::Id;

use super::entries::Entry;
use crate::effect_bar::spawn_effect_icon;
use crate::item_art::{ItemPicture, character_look_at};
use crate::widgets::{ITEM_EDGE, Pressable, TextSize, spawn_progress_bar};

/// The picture's size, square (`Look::Character`, as tokens show): a
/// member's, and a companion's.
pub(super) const PORTRAIT: f32 = 48.0;
const SMALL_PORTRAIT: f32 = 32.0;
/// The bars' lengths (a member's, a companion's) and height.
const BAR_WIDTH: f32 = 110.0;
const SMALL_BAR_WIDTH: f32 = 80.0;
const BAR_HEIGHT: f32 = 8.0;
const SMALL_BAR_HEIGHT: f32 = 6.0;
/// An effect icon's size under the bars: a member's, a companion's.
const ICON: f32 = 18.0;
const SMALL_ICON: f32 = 14.0;
/// Inside an entry.
const GAP: f32 = 6.0;
const PADDING: f32 = 4.0;
/// Behind an entry: dark, as the map's hover box.
const BEHIND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// The vitals circle's colours (`vitals/paint.rs`), over black.
pub(super) const HEALTH: Color = Color::srgb_u8(200, 30, 35);
pub(super) const MANA: Color = Color::srgb_u8(40, 85, 225);
const TRACK: Color = Color::BLACK;
/// Offline or knocked out: picture and name faint.
const FAINT: Color = Color::srgba(0.6, 0.6, 0.6, 0.5);
const NAME: Color = Color::srgb(0.95, 0.92, 0.85);

/// On an entry: the member or companion it stands for (a click or tap
/// targets them).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MemberEntry(pub Id);

/// On a bar: whose, and whether it is Mana (else Health).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct MemberBar {
    pub who: Id,
    pub mana: bool,
}

/// Sizes of an entry's parts.
struct Sizes {
    portrait: f32,
    bar: (f32, f32),
    icon: f32,
}

impl Sizes {
    fn of(small: bool) -> Self {
        match small {
            false => Self {
                portrait: PORTRAIT,
                bar: (BAR_WIDTH, BAR_HEIGHT),
                icon: ICON,
            },
            true => Self {
                portrait: SMALL_PORTRAIT,
                bar: (SMALL_BAR_WIDTH, SMALL_BAR_HEIGHT),
                icon: SMALL_ICON,
            },
        }
    }
}

/// One entry: picture on the left, name, bars and effects beside it.
pub(super) fn spawn_entry(column: &mut ChildSpawnerCommands, entry: &Entry, assets: &AssetServer) {
    let sizes = Sizes::of(entry.small);
    let node = Node {
        column_gap: px(GAP),
        padding: UiRect::all(px(PADDING)),
        border_radius: BorderRadius::all(px(4.0)),
        align_items: AlignItems::FlexStart,
        ..default()
    };
    let shown = (
        node,
        BackgroundColor(BEHIND),
        Pressable,
        MemberEntry(entry.id),
    );
    let mut spawned = column.spawn(shown);
    if let Some(given) = entry.given {
        spawned.insert(given);
    }
    spawned.with_children(|inside| {
        spawn_portrait(inside, entry, sizes.portrait);
        let side = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        };
        inside.spawn(side).with_children(|side| {
            let colour = if entry.faint { FAINT } else { NAME };
            let name = (Text::new(entry.name.clone()), TextColor(colour));
            side.spawn((name, TextSize::Small.font()));
            if entry.bars.0 {
                spawn_bar(side, entry.id, false, sizes.bar);
            }
            if entry.bars.1 {
                spawn_bar(side, entry.id, true, sizes.bar);
            }
            let row = Node {
                column_gap: px(2),
                flex_wrap: FlexWrap::Wrap,
                max_width: px(sizes.bar.0),
                ..default()
            };
            side.spawn(row).with_children(|row| {
                for effect in &entry.effects {
                    spawn_effect_icon(row, effect, sizes.icon, assets);
                }
            });
        });
    });
}

/// Their picture as their token shows them, faint while offline or out.
fn spawn_portrait(inside: &mut ChildSpawnerCommands, entry: &Entry, size: f32) {
    let look = &entry.look;
    let node = Node {
        width: px(size),
        height: px(size),
        border: UiRect::all(px(1)),
        ..default()
    };
    let tint = if entry.faint { FAINT } else { Color::WHITE };
    let image = ImageNode::default().with_color(tint);
    let edge = BorderColor::from(ITEM_EDGE);
    let picture = character_look_at(
        look.kind,
        look.gender,
        look.stage,
        &look.appearance,
        &look.worn,
    );
    match picture {
        Some(look) => {
            let pixels = size as u32;
            inside.spawn((node, edge, image, ItemPicture { look, pixels }));
        }
        None => {
            inside.spawn((node, edge));
        }
    }
}

/// A Health or Mana bar, empty until `bars.rs` fills it.
fn spawn_bar(side: &mut ChildSpawnerCommands, who: Id, mana: bool, (width, height): (f32, f32)) {
    let node = Node {
        width: px(width),
        height: px(height),
        border_radius: BorderRadius::all(px(2.0)),
        overflow: Overflow::clip(),
        ..default()
    };
    let fill = if mana { MANA } else { HEALTH };
    spawn_progress_bar(side, 0.0, (TRACK, fill), node, ()).insert(MemberBar { who, mana });
}
