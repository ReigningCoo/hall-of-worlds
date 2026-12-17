//! What the player does on a talk panel: choosing a quest from the list,
//! Accept, Decline, Complete and Back, and a shop's Trade (closing the panel
//! and opening the trade window on its keeper). Taking or handing in a quest
//! asks the giver again after, so the panel shows what they have now. A tap
//! arrives as a press, so all of it works by touch. The tabs and the
//! Hirelings page are `hiring.rs`'s.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{ClientMessage, QuestAsk};

use super::{Keepers, OpenTalk, OpenTalks};
use crate::connection::ToServer;
use crate::dom::{UiEvent, UiValue};

pub(super) fn read_events(
    mut events: MessageReader<UiEvent>,
    mut open: ResMut<OpenTalks>,
    keepers: Res<Keepers>,
    mut to_server: MessageWriter<ToServer>,
    mut commands: Commands,
) {
    for event in events.read() {
        let (("talk", name), Some(key)) = (event.id.parts(), event.id.which()) else {
            continue;
        };
        if name == "trade" && event.value == UiValue::Pressed {
            trade(&mut open, key, &keepers, &mut to_server, &mut commands);
            continue;
        }
        let Some(talk) = open.by_key(key) else {
            continue;
        };
        // The tabs and the Hirelings page first.
        let hiring = talk.hiring.event(name, &event.value, event.id.index());
        let asks = match (hiring, &event.value) {
            (Some(asks), _) => {
                talk.dirty = true;
                asks
            }
            (None, UiValue::Pressed) => pressed(talk, name, event.id.index()),
            _ => Vec::new(),
        };
        for ask in asks {
            to_server.write(ToServer(ClientMessage::Quest(ask)));
        }
    }
}

/// A shop's Trade: its panel closes and the trade window opens on its keeper,
/// as the trade window's dropdown opens one.
fn trade(
    open: &mut OpenTalks,
    key: Id,
    keepers: &Keepers,
    to_server: &mut MessageWriter<ToServer>,
    commands: &mut Commands,
) {
    let Some(at) = open.0.iter().position(|talk| talk.key() == key) else {
        return;
    };
    let talk = open.0.remove(at);
    commands.entity(talk.panel).try_despawn();
    if let Some(keeper) = keepers.0.get(&talk.building) {
        let with = keeper.id;
        to_server.write(ToServer(ClientMessage::OpenTrade { with }));
    }
}

/// A button: what to ask the server, if anything.
fn pressed(talk: &mut OpenTalk, name: &str, at: Option<usize>) -> Vec<QuestAsk> {
    talk.dirty = true;
    talk.refused = None;
    let chosen = talk.chosen;
    // Asking again after, so the list is what the giver has now.
    let and_again = |ask: QuestAsk| match talk.town {
        Some(town) => vec![
            ask,
            QuestAsk::Talk {
                town,
                building: talk.building,
            },
        ],
        None => vec![ask],
    };
    match name {
        "offer" => {
            let offer = at.and_then(|at| talk.offers.get(at));
            talk.chosen = offer.map(|offer| offer.id);
            Vec::new()
        }
        "accept" => match chosen {
            Some(id) => and_again(QuestAsk::Accept(id)),
            None => Vec::new(),
        },
        "turn_in" => match chosen {
            Some(id) => and_again(QuestAsk::TurnIn(id)),
            None => Vec::new(),
        },
        // Going in closes the panel, as any new level does.
        "enter" => chosen.map(QuestAsk::Enter).into_iter().collect(),
        "decline" | "back" => {
            talk.chosen = None;
            talk.ended = None;
            Vec::new()
        }
        _ => Vec::new(),
    }
}
