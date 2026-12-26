//! Answering what a client asks about quests (`QuestAsk`), in turn with the
//! player's steps, as talking and handing in go by where they stand.

use bevy::prelude::*;
use shared::protocol::{Offer, QuestAsk, QuestNews, QuestRefusal, ServerMessage};
use shared::quest::QuestId;

use super::clock::unix_now;
use super::planets::tell_planets;
use super::{accept, give_up, log, offers, send_markers, turn_in};
use crate::ServerWorld;
use crate::connections::Client;
use crate::sites::beside_giver;

/// Answers one ask. `false` if the client has gone. In the inn, which the
/// home world keeps, those about the character's own world wait for it
/// (`answer_from_inn`); the rest there are the inn's own or refused, as no
/// town's giver is beside them.
pub(crate) fn answer_quest(client: &mut Client, world: &mut ServerWorld, ask: QuestAsk) -> bool {
    if client.inn.from.is_some() && matches!(ask, QuestAsk::Abandon(_) | QuestAsk::Log) {
        client.quest_seen.ask_from_inn(ask);
        return true;
    }
    answer(client, world, ask)
}

/// Answers one ask in `world`, the character's own (or the inn's, of the inn).
pub(super) fn answer(client: &mut Client, world: &mut ServerWorld, ask: QuestAsk) -> bool {
    let now = unix_now();
    match ask {
        QuestAsk::Talk { town, building } => {
            if !beside_giver(client, world, town, building) {
                warn!("{} talked to a giver they aren't beside", client.in_log());
                return true;
            }
            let offers = (offers::giver_offers(client, world, town, building, now).into_iter())
                .map(|offered| Offer {
                    id: offered.quest.id,
                    kind: offered.quest.kind,
                    giver: offered.quest.story.cast.giver().person.clone(),
                    state: offered.state,
                })
                .collect();
            let talk = QuestNews::Talk {
                town,
                building,
                offers,
            };
            // A town Inn's or Tavern's hireling board, after (PR 10).
            client.link.send(&ServerMessage::Quest(talk))
                && super::tell_board(client, world, town, building)
        }
        QuestAsk::Markers { town } => {
            if client.quest_seen.town() != Some(town) {
                warn!(
                    "{} asked for the markers of a town they aren't in",
                    client.in_log()
                );
                return true;
            }
            send_markers(client, world, town, now)
        }
        // Answered with the group's size by `connections`' `act`
        // (`accept_quest`); this is for tests.
        QuestAsk::Accept(id) => accept::accept(client, world, id, now, true),
        // Giving it up takes them out of its dungeon, as an exit would, and
        // no exit can be taken in a fight (owner).
        QuestAsk::Abandon(id)
            if super::dungeon::in_copy_of(client, id)
                && client.sheet.vitals.fighting(world.action_clock.ticks()) =>
        {
            info!("Refused giving up a quest while fighting in its dungeon");
            accept::refuse(client, id, QuestRefusal::Fighting)
        }
        QuestAsk::Abandon(id) => give_up::end(client, world, id, false, now),
        QuestAsk::TurnIn(id) => turn_in::turn_in(client, world, id, now, true),
        QuestAsk::Enter(id) => super::dungeon::enter(client, world, id, true),
        QuestAsk::Log => {
            let whole = log::whole_log(client, world);
            client.link.send(&ServerMessage::Quest(whole))
        }
        QuestAsk::PlanetLog(planet) => {
            client.quest_seen.ask_planet_log(planet);
            true
        }
        QuestAsk::Planets => tell_planets(client),
        QuestAsk::Track(id) => track(client, id),
        // The Way Inn's tutorial quests, Garrick's.
        QuestAsk::Inn(ask) => super::tutorial::answer_inn(client, world, ask),
        // Answered with the group's size by `connections`' `act`; this is for
        // tests and is never reached otherwise.
        QuestAsk::Hire(hire) => {
            let size = shared::group::DEFAULT_GROUP_SIZE;
            crate::companions::hire(client, world, hire, size)
        }
    }
}

/// Follows a quest taken on this planet (or none). One not taken is refused
/// by answering with what is followed now.
fn track(client: &mut Client, id: Option<QuestId>) -> bool {
    let book = &mut client.character.quests;
    if id.is_none_or(|id| book.taken.contains_key(&id)) {
        book.tracked = id;
        // One quest followed: a town quest in place of Garrick's.
        if id.is_some() && client.inn.tutorial.saved.followed.take().is_some() {
            client.unsaved = true;
        }
    }
    let news = QuestNews::Tracked(book.tracked);
    client.link.send(&ServerMessage::Quest(news))
}
