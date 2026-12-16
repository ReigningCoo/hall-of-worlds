//! What the player does on an inn panel: Accept and Complete (each followed
//! by talking to Garrick again, so the panel shows what he has now; walking
//! back up to him first if he has wandered out of reach), Decline
//! (closing the panel), Back (after a quest handed in), the barkeep's
//! Trade (closing the panel and opening the trade window on them) and a
//! room's button on Garrick's or a barkeep's (buying it). A tap
//! arrives as a press, so all of it works by touch.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, InnAsk};

use super::open::ask_folk;
use super::state::{Asking, InnTalks};
use crate::common::{Other, SpotPosition};
use crate::connection::ToServer;
use crate::dom::{UiEvent, UiValue};
use crate::player::{Approach, Player};

/// Where the player and the folk are.
type Places<'w, 's> = (
    Single<'w, 's, &'static SpotPosition, With<Player>>,
    Query<'w, 's, (&'static Other, &'static SpotPosition), Without<Player>>,
);

#[allow(clippy::too_many_arguments)]
pub(in crate::talk) fn read_inn_events(
    mut events: MessageReader<UiEvent>,
    mut open: ResMut<InnTalks>,
    (player, folk): Places,
    (mut asking, mut approach): (ResMut<Asking>, MessageWriter<Approach>),
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    for event in events.read() {
        let (("talk", name), Some(key)) = (event.id.parts(), event.id.which()) else {
            continue;
        };
        if event.value != UiValue::Pressed {
            continue;
        }
        let Some(at) = open.0.iter().position(|talk| talk.mob == key) else {
            continue;
        };
        let talk = &mut open.0[at];
        talk.dirty = true;
        talk.refused = None;
        let quest = talk.offer.map(|offer| offer.quest);
        let mob = talk.mob;
        let asks = match (name, quest) {
            ("accept", Some(quest)) => vec![InnAsk::Accept(quest), InnAsk::Talk { mob }],
            ("turn_in", Some(quest)) => vec![InnAsk::TurnIn(quest), InnAsk::Talk { mob }],
            ("back", _) => {
                talk.ended = None;
                Vec::new()
            }
            // A room's button is numbered by its tier.
            ("room", _) => (event.id.index())
                .and_then(|tier| u8::try_from(tier).ok())
                .map(|tier| vec![InnAsk::BuyRoom(tier)])
                .unwrap_or_default(),
            ("decline", _) | ("trade", _) => {
                let talk = open.0.remove(at);
                commands.entity(talk.panel).try_despawn();
                if name == "trade" {
                    let with = talk.mob;
                    to_server.write(ToServer(ClientMessage::OpenTrade { with }));
                }
                Vec::new()
            }
            _ => Vec::new(),
        };
        if asks.is_empty() {
            continue;
        }
        // Gone from sight: nothing to ask them.
        let Some((_, at)) = folk.iter().find(|(other, _)| other.id == mob) else {
            continue;
        };
        let ways = (&mut *asking, &mut approach, &mut to_server);
        ask_folk((mob, at.0), player.0, asks, ways);
    }
}
