//! One entry per other member down the left: their picture, their name, a
//! Health bar over a Mana bar (the vitals circle's red and blue), and a row of
//! small effect icons under them (the effect bar's, shaded as they run out,
//! with its popup). Greyed with no bars while they are offline. Drawn again
//! whenever who is shown, how they look or which effects show changes; the
//! bars are kept full by `bars.rs`.

use bevy::prelude::*;
use shared::bonus::Effect;
use shared::group::Member;
use shared::id::Id;

use super::members::MembersCanvas;
use crate::common::{OwnGroup, ServerTick};
use crate::effect_bar::{spawn_effect_icon, timed};
use crate::item_art::{ItemPicture, character_look_at};
use crate::widgets::{ITEM_EDGE, Pressable, TextSize, spawn_progress_bar};

/// The picture's size, square (`Look::Character`, as tokens show).
pub(super) const PORTRAIT: f32 = 48.0;
/// The bars' length and height.
const BAR_WIDTH: f32 = 110.0;
const BAR_HEIGHT: f32 = 8.0;
/// An effect icon's size under the bars.
const ICON: f32 = 18.0;
/// Between entries, and inside one.
const GAP: f32 = 6.0;
const PADDING: f32 = 4.0;
/// Behind an entry: dark, as the map's hover box.
const BEHIND: Color = Color::srgba(0.0, 0.0, 0.0, 0.55);
/// The vitals circle's colours (`vitals/paint.rs`), over black.
pub(super) const HEALTH: Color = Color::srgb_u8(200, 30, 35);
pub(super) const MANA: Color = Color::srgb_u8(40, 85, 225);
const TRACK: Color = Color::BLACK;
/// A member offline: their picture and name faint.
const OFFLINE: Color = Color::srgba(0.6, 0.6, 0.6, 0.5);
const NAME: Color = Color::srgb(0.95, 0.92, 0.85);

/// On an entry: the member it stands for (a click or tap targets them).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MemberEntry(pub Id);

/// On a bar: whose, and whether it is Mana (else Health).
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct MemberBar {
    pub who: Id,
    pub mana: bool,
}

/// What the entries show: each member and their effects showing.
type Shown = Vec<(Member, Vec<Effect>)>;

/// The other members, in the server's order, with their effects showing at
/// tick `now` (none before it is known, or while they are offline).
pub(super) fn shown(group: &OwnGroup, now: Option<f64>) -> Shown {
    let others = group.members.iter().filter(|m| Some(m.id) != group.me);
    others
        .map(|member| {
            let effects = group.effects.get(&member.id).map(Vec::as_slice);
            let showing = match (now, effects) {
                (Some(now), Some(effects)) if member.online => {
                    timed(effects, now).cloned().collect()
                }
                _ => Vec::new(),
            };
            (member.clone(), showing)
        })
        .collect()
}

pub(super) fn draw_entries(
    (group, clock, time): (Res<OwnGroup>, Res<ServerTick>, Res<Time>),
    canvas: Option<Single<Entity, With<MembersCanvas>>>,
    added: Query<(), Added<MembersCanvas>>,
    assets: Res<AssetServer>,
    mut drawn: Local<Shown>,
    mut commands: Commands,
) {
    let Some(canvas) = canvas else {
        return;
    };
    let now = shown(&group, clock.now(time.elapsed_secs_f64()));
    if now == *drawn && added.is_empty() {
        return;
    }
    let column = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(GAP),
        ..default()
    };
    let mut canvas = commands.entity(*canvas);
    canvas.despawn_related::<Children>();
    canvas.with_children(|inside| {
        inside.spawn(column).with_children(|column| {
            for (member, effects) in &now {
                spawn_entry(column, member, effects, &assets);
            }
        });
    });
    *drawn = now;
}

/// One member's entry: picture on the left, name, bars and effects beside it.
fn spawn_entry(
    column: &mut ChildSpawnerCommands,
    member: &Member,
    effects: &[Effect],
    assets: &AssetServer,
) {
    let node = Node {
        column_gap: px(GAP),
        padding: UiRect::all(px(PADDING)),
        border_radius: BorderRadius::all(px(4.0)),
        align_items: AlignItems::FlexStart,
        ..default()
    };
    let entry = (
        node,
        BackgroundColor(BEHIND),
        Pressable,
        MemberEntry(member.id),
    );
    column.spawn(entry).with_children(|entry| {
        spawn_portrait(entry, member);
        let side = Node {
            flex_direction: FlexDirection::Column,
            row_gap: px(3),
            ..default()
        };
        entry.spawn(side).with_children(|side| {
            let colour = if member.online { NAME } else { OFFLINE };
            let name = (Text::new(member.name.clone()), TextColor(colour));
            side.spawn((name, TextSize::Small.font()));
            if member.online {
                spawn_bar(side, member.id, false);
                spawn_bar(side, member.id, true);
            }
            let row = Node {
                column_gap: px(2),
                flex_wrap: FlexWrap::Wrap,
                max_width: px(BAR_WIDTH),
                ..default()
            };
            side.spawn(row).with_children(|row| {
                for effect in effects {
                    spawn_effect_icon(row, effect, ICON, assets);
                }
            });
        });
    });
}

/// Their picture as their token shows them, faint while they are offline.
fn spawn_portrait(entry: &mut ChildSpawnerCommands, member: &Member) {
    let look = &member.look;
    let node = Node {
        width: px(PORTRAIT),
        height: px(PORTRAIT),
        border: UiRect::all(px(1)),
        ..default()
    };
    let tint = if member.online { Color::WHITE } else { OFFLINE };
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
            let pixels = PORTRAIT as u32;
            entry.spawn((node, edge, image, ItemPicture { look, pixels }));
        }
        None => {
            entry.spawn((node, edge));
        }
    }
}

/// A Health or Mana bar, empty until `bars.rs` fills it.
fn spawn_bar(side: &mut ChildSpawnerCommands, who: Id, mana: bool) {
    let node = Node {
        width: px(BAR_WIDTH),
        height: px(BAR_HEIGHT),
        border_radius: BorderRadius::all(px(2.0)),
        overflow: Overflow::clip(),
        ..default()
    };
    let fill = if mana { MANA } else { HEALTH };
    spawn_progress_bar(side, 0.0, (TRACK, fill), node, ()).insert(MemberBar { who, mana });
}
