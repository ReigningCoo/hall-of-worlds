//! Coming to the Astrolabe: a click or tap on it (or its key, or Use) turns to
//! it and opens its panel in reach, or else walks up to it and does so on
//! arriving; walking anywhere else calls that off.

use bevy::prelude::*;
use shared::inn;
use shared::spot::Spot;

use super::markup::ASTROLABE;
use super::state::{Open, Panel};
use crate::common::{
    Astrolabe, CurrentDungeon, FaceTowards, SpotPosition, UseAstrolabe, front_cell, nearest_cell,
};
use crate::dom::{Dom, document, top_strip};
use crate::player::{Arrived, Player, TakeStep, TravelTo, Walking};

/// Where the panel first goes: left of the Astrolabe, which the view is
/// centred near.
const AT: Vec2 = Vec2::new(8.0, 40.0);

/// The cell in front of it they are walking to, to use it.
#[derive(Resource, Default)]
pub(super) struct Heading(Option<(i64, i64)>);

/// Walking anywhere else, or a step of their own: they aren't going to it.
pub(super) fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut heading: ResMut<Heading>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let elsewhere = (journeys.read()).any(|to| Some((to.x, to.y)) != heading.0);
    if stepped || elsewhere {
        heading.0 = None;
    }
}

pub(super) fn use_astrolabe(
    mut asked: MessageReader<UseAstrolabe>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&SpotPosition, With<Player>>,
    (mut heading, mut panel): (ResMut<Heading>, ResMut<Panel>),
    (mut travel, mut face): (MessageWriter<TravelTo>, MessageWriter<FaceTowards>),
    mut dom: Dom,
    mut commands: Commands,
) {
    if asked.read().count() == 0 {
        return;
    }
    let at = player.0;
    if Astrolabe::in_reach(&dungeon, at) {
        heading.0 = None;
        face.write(turning_to_it(at));
        open_panel(&mut panel, &mut dom, &mut commands);
    } else if let Some((x, y)) = front_cell(&dungeon.level, at, &inn::astrolabe()) {
        heading.0 = Some((x, y));
        travel.write(TravelTo { x, y });
    }
}

/// Arriving in front of it.
pub(super) fn open_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    dungeon: Res<CurrentDungeon>,
    (mut heading, mut panel): (ResMut<Heading>, ResMut<Panel>),
    mut face: MessageWriter<FaceTowards>,
    mut dom: Dom,
    mut commands: Commands,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    let here = Spot::middle_of((x, y));
    if heading.0.take() == Some((x, y)) && Astrolabe::in_reach(&dungeon, here) {
        face.write(turning_to_it(here));
        open_panel(&mut panel, &mut dom, &mut commands);
    }
}

fn turning_to_it(at: Spot) -> FaceTowards {
    FaceTowards(Spot::middle_of(nearest_cell(at, &inn::astrolabe())))
}

/// Opens the panel, or brings it to the front.
fn open_panel(panel: &mut Panel, dom: &mut Dom, commands: &mut Commands) {
    if panel.0.is_some() {
        dom.raise("astrolabe/panel");
        return;
    }
    let entity = commands
        .spawn(document(&ASTROLABE))
        .insert(top_strip())
        .id();
    dom.start_at("astrolabe/panel", AT);
    panel.0 = Some(Open::new(entity));
}
