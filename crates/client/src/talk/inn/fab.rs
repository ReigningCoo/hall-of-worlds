//! Talk in the menu of choices (`common::FabMenu`), on The Way Inn's folk
//! (`Talks`): as a click on them, at once within reach, else walking up to
//! them first (`ask_folk`).

use bevy::prelude::*;
use shared::protocol::InnAsk;

use super::open::ask_folk;
use super::state::{Asking, near_folk};
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, Other, SpotPosition,
    fab_slot,
};
use crate::connection::ToServer;
use crate::player::{Approach, Player};

const TALK: &str = "talk";

/// Offers Talk, out of reach beyond `TALK_CELLS`.
pub(in crate::talk) fn offer_talk(
    mut menu: ResMut<FabMenu>,
    others: Query<(&Other, &SpotPosition)>,
    player: Single<&SpotPosition, With<Player>>,
) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Talks)) else {
        return;
    };
    let FabThing::Creature(id) = target.thing else {
        return;
    };
    let near = (others.iter()).any(|(other, at)| other.id == id && near_folk(player.0, at.0));
    let state = match near {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let icon = FabIcon::Icon("skoll/talk");
    menu.offer(FabItem::new(TALK, icon, "Talk", fab_slot::TALK).with_state(state));
}

/// Talk picked: asked at once within reach, else once walked up to them.
pub(in crate::talk) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    others: Query<(&Other, &SpotPosition)>,
    player: Single<&SpotPosition, With<Player>>,
    mut asking: ResMut<Asking>,
    mut approach: MessageWriter<Approach>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read().filter(|chosen| chosen.key == TALK) {
        let FabThing::Creature(id) = chosen.target.thing else {
            continue;
        };
        let Some((_, at)) = others.iter().find(|(other, _)| other.id == id) else {
            continue;
        };
        let asks = vec![InnAsk::Talk { mob: id }];
        let ways = (&mut *asking, &mut approach, &mut to_server);
        ask_folk((id, at.0), player.0, asks, ways);
    }
}
