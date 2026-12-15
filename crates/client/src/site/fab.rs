//! Enter in the menu of choices (`common::FabMenu`), on a world map poi or
//! World Gate (`FabCategory::Portal`): there, it asks the server to go in;
//! further off it is grey, and picking it travels there and goes in on
//! arrival, as a click on the portal does.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::Heading;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, MapPosition, Portal,
    fab_slot,
};
use crate::connection::ToServer;
use crate::player::{Player, TravelTo};

const ENTER: &str = "portal.enter";

/// Whether the player stands on the portal's point.
fn there(player: &MapPosition, point: Option<(i64, i64)>) -> bool {
    point == Some((player.x, player.y))
}

/// Offers Enter on a poi or World Gate: grey until the player is on it.
pub(super) fn offer_enter(mut menu: ResMut<FabMenu>, player: Single<&MapPosition, With<Player>>) {
    let Some(target) = menu.target().filter(|t| t.has(FabCategory::Portal)) else {
        return;
    };
    let state = match there(&player, target.cell) {
        true => FabState::Ready,
        false => FabState::OutOfReach("Too far".to_owned()),
    };
    let icon = FabIcon::Icon("delapouite/open-gate");
    menu.offer(FabItem::new(ENTER, icon, "Enter", fab_slot::ENTER).with_state(state));
}

/// Enter picked: in at once when there, else travel there and in on arrival.
pub(super) fn enter(
    mut chosen: MessageReader<FabChosen>,
    portals: Query<(&MapPosition, &Portal)>,
    player: Single<&MapPosition, With<Player>>,
    mut heading: ResMut<Heading>,
    mut travel: MessageWriter<TravelTo>,
    mut to_server: MessageWriter<ToServer>,
) {
    for chosen in chosen.read().filter(|c| c.key == ENTER) {
        let FabThing::Token(token) = chosen.target.thing else {
            continue;
        };
        let Ok((position, portal)) = portals.get(token) else {
            continue;
        };
        if !there(&player, Some((position.x, position.y))) {
            heading.0 = Some(token);
            travel.write(TravelTo {
                x: position.x,
                y: position.y,
            });
            continue;
        }
        heading.0 = None;
        to_server.write(ToServer(match portal {
            Portal::Poi(poi) => ClientMessage::EnterSite { chunk: poi.chunk },
            Portal::Gate(gate) => ClientMessage::EnterGate {
                entrance: gate.entrance,
            },
        }));
    }
}
