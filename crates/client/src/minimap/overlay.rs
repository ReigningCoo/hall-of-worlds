//! The marks layer: a see-through picture over each map holding only what
//! moves (the player's mark, dots for mobs and other players, the followed
//! quest's dots, the player's group mates and companions), so that
//! someone stepping redraws this layer and not the map under it.

use bevy::prelude::*;
use bevy::render::render_resource::Extent3d;

use super::MapPictures;
use super::canvas::Canvas;
use super::group_dots::{companion_marks, group_marks};
use super::marks::player_mark;
use super::others::{Seen, draw_others, seen};
use super::projection::Projection;
use super::quest_dots::{QuestMarks, draw_quest_dots};
use crate::common::{
    Companioned, CurrentDungeon, GameView, MapPosition, Other, OtherLevels, OwnGroup,
    SmoothPosition,
};
use crate::player::Player;
use crate::quests::{InnMarks, TrackedDots};

/// What the map under the marks was last drawn with, which they must match:
/// set by `draw_maps` whenever it draws.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Under {
    pub(super) projection: Projection,
    pub(super) size: (u32, u32),
    pub(super) full_map: bool,
    /// The circle dots are cut to (centre, radius): inside the minimap's
    /// border, or `None` on the full map.
    pub(super) inside: Option<((f32, f32), f32)>,
    /// The marks' size against their own: the zoom times the screen's pixels.
    pub(super) mark: f32,
    /// Another floor than the player's is shown, which way theirs is.
    pub(super) other_floor: Option<bool>,
    /// The world's width where places wrap round: in points on the world map,
    /// in cells in the wilderness (`wrap_of`).
    pub(super) wrap: Option<i64>,
}

/// How far it is round a planet `width` points wide on the map drawn, if it
/// goes round: the world map in points, the wilderness (`wild`) in cells.
pub(super) fn wrap_of(view: GameView, wild: bool, width: i64) -> Option<i64> {
    match view {
        GameView::WorldMap => Some(width),
        GameView::Dungeon if wild => Some(width * shared::wilderness::SCALE),
        _ => None,
    }
}

/// The map the marks go over, as last drawn.
#[derive(Resource, Default)]
pub(super) struct MarksLayer(pub(super) Option<Under>);

/// What the marks were last drawn from: if nothing here changes, they needn't be.
#[derive(PartialEq)]
pub(super) struct MarksFrom {
    under: Under,
    player: (f64, f64),
    others: Vec<Seen>,
    quest: QuestMarks,
    group: QuestMarks,
    companions: QuestMarks,
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_marks(
    layer: Res<MarksLayer>,
    pictures: Res<MapPictures>,
    mut images: ResMut<Assets<Image>>,
    player: Single<&SmoothPosition, With<Player>>,
    dungeon: Res<CurrentDungeon>,
    levels: Res<OtherLevels>,
    others: super::others::Others,
    companions: Query<&MapPosition, (With<Other>, With<Companioned>)>,
    (dots, wanting): (Res<TrackedDots>, Res<InnMarks>),
    group: Res<OwnGroup>,
    view: Res<State<GameView>>,
    mut last: Local<Option<MarksFrom>>,
) {
    let Some(under) = layer.0 else {
        return;
    };
    let spot = levels.spot(&dungeon, (player.x, player.y));
    let now = MarksFrom {
        under,
        player: spot,
        // Others are only on the player's floor.
        others: match under.other_floor {
            Some(_) => Vec::new(),
            None => seen(&others, &wanting, spot, under.wrap),
        },
        quest: QuestMarks::of(&dots, spot, &under),
        group: group_marks(&group, spot, &under, *view.get() == GameView::WorldMap),
        companions: companion_marks(&companions, spot, &under),
    };
    if last.as_ref() == Some(&now) {
        return;
    }
    let picture = if under.full_map {
        &pictures.full_marks
    } else {
        &pictures.minimap_marks
    };
    let Some(mut image) = images.get_mut(picture) else {
        return;
    };
    let (width, height) = under.size;
    if image.width() != width || image.height() != height {
        image.resize(Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        });
    }
    let Some(pixels) = image.data.as_mut() else {
        return;
    };
    let mut canvas = Canvas {
        pixels,
        width,
        height,
    };
    paint(&mut canvas, &now);
    *last = Some(now);
}

/// Paints the marks on a cleared layer: the followed quest's dots, then
/// others, then group mates (over their own dot when also seen), so the
/// player is on top.
pub(super) fn paint(canvas: &mut Canvas, from: &MarksFrom) {
    canvas.fill([0, 0, 0, 0]);
    let under = &from.under;
    draw_quest_dots(canvas, under, &from.quest);
    draw_others(canvas, under, &from.others);
    draw_quest_dots(canvas, under, &from.companions);
    draw_quest_dots(canvas, under, &from.group);
    let player_at = under.projection.to_picture(from.player.0, from.player.1);
    player_mark(
        canvas,
        player_at,
        under.mark,
        under.full_map,
        under.other_floor,
    );
}

/// `MarksFrom` for tests.
#[cfg(test)]
pub(super) fn marks_from(under: Under, player: (f64, f64), others: Vec<Seen>) -> MarksFrom {
    MarksFrom {
        under,
        player,
        others,
        quest: QuestMarks::default(),
        group: QuestMarks::default(),
        companions: QuestMarks::default(),
    }
}

#[cfg(test)]
mod tests;
