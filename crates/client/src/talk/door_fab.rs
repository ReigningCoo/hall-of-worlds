//! Town doors in the menu of choices (FAB menu plan PR 3): a building's door
//! is someone to talk to (`Talks`, found by `dungeon_map`) and a shop's
//! keeper trades (`Trades`, found here from `Keepers`). Talk is a click on
//! the door (`open.rs`: the panel asked for beside it, else walked to); Trade
//! opens the trade window on the keeper as the shop panel's Trade does,
//! beside the door at once, else on arriving in front of it.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::state::{Keepers, beside, front_of};
use crate::common::{
    CurrentDungeon, FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabPart, FabState,
    MapPosition, fab_slot,
};
use crate::connection::ToServer;
use crate::dungeon_map::DoorClicked;
use crate::player::{Arrived, Player, TakeStep, TravelTo, Walking};

const TALK: &str = "door.talk";
const TRADE: &str = "door.trade";

/// The shop whose door the player is walking to, to trade on arriving in
/// front of it.
#[derive(Resource, Default)]
pub(super) struct TradeHeading(Option<(u16, (i64, i64))>);

/// A menu just opened: a shop's door trades.
pub(super) fn find_shops(mut menu: ResMut<FabMenu>, keepers: Res<Keepers>) {
    let Some(open) = menu.fresh_mut() else {
        return;
    };
    for thing in &mut open.things {
        if let FabPart::Building(id) = thing.part
            && keepers.0.contains_key(&id)
        {
            thing.categories.add(FabCategory::Trades);
        }
    }
}

/// Offers Talk on a building's door and Trade on a shop's.
pub(super) fn offer_door(
    mut menu: ResMut<FabMenu>,
    dungeon: Res<CurrentDungeon>,
    player: Single<&MapPosition, With<Player>>,
) {
    let Some(target) = menu.target() else {
        return;
    };
    let FabPart::Building(id) = target.part else {
        return;
    };
    let Some(building) = dungeon.buildings.iter().find(|b| b.id == id) else {
        return;
    };
    let state = match beside(**player, building.door) {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let trades = target.has(FabCategory::Trades);
    if target.has(FabCategory::Talks) {
        let talk = FabItem::new(TALK, FabIcon::Icon("skoll/talk"), "Talk", fab_slot::TALK);
        menu.offer(talk.with_state(state.clone()));
    }
    if trades {
        let trade = FabItem::new(TRADE, FabIcon::Icon("lorc/trade"), "Trade", fab_slot::TRADE);
        menu.offer(trade.with_state(state));
    }
}

/// Talk or Trade picked at a door.
pub(super) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    (dungeon, keepers): (Res<CurrentDungeon>, Res<Keepers>),
    player: Single<&MapPosition, With<Player>>,
    mut heading: ResMut<TradeHeading>,
    (mut door, mut travel): (MessageWriter<DoorClicked>, MessageWriter<TravelTo>),
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read() {
        let FabPart::Building(id) = chosen.target.part else {
            continue;
        };
        if chosen.key == TALK {
            door.write(DoorClicked { building: id });
        }
        if chosen.key != TRADE {
            continue;
        }
        let building = dungeon.buildings.iter().find(|b| b.id == id);
        let (Some(building), Some(keeper)) = (building, keepers.0.get(&id)) else {
            continue;
        };
        if beside(**player, building.door) {
            heading.0 = None;
            let with = keeper.id;
            to_server.write(ToServer(ClientMessage::OpenTrade { with }));
        } else {
            let front = front_of(building);
            heading.0 = Some((id, front));
            travel.write(TravelTo {
                x: front.0,
                y: front.1,
            });
        }
    }
}

/// Walking anywhere else, or a step of their own: not going to trade.
pub(super) fn change_of_mind(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    mut heading: ResMut<TradeHeading>,
) {
    let stepped = steps.read().count() + walking.read().count() > 0;
    let front = heading.0.map(|(_, front)| front);
    let elsewhere = (journeys.read()).any(|journey| Some((journey.x, journey.y)) != front);
    if stepped || elsewhere {
        heading.0 = None;
    }
}

/// Arriving in front of the shop: the trade window on its keeper.
pub(super) fn trade_on_arrival(
    mut arrivals: MessageReader<Arrived>,
    mut heading: ResMut<TradeHeading>,
    keepers: Res<Keepers>,
    mut to_server: MessageWriter<ToServer>,
) {
    let Some(&Arrived { x, y }) = arrivals.read().last() else {
        return;
    };
    if let Some((id, front)) = heading.0.take()
        && front == (x, y)
        && let Some(keeper) = keepers.0.get(&id)
    {
        let with = keeper.id;
        to_server.write(ToServer(ClientMessage::OpenTrade { with }));
    }
}
