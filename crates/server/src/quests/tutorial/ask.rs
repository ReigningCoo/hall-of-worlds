//! Answering what a client asks of the tutorial (`QuestAsk::Inn`), in turn
//! with the player's steps, as talking and handing in go by where they stand.

use shared::protocol::{InnAsk, QuestNews, ServerMessage};

use super::news::{tell_book, tell_changed};
use crate::ServerWorld;
use crate::connections::Client;

/// Answers one ask. `false` if the client has gone.
pub(crate) fn answer_inn(client: &mut Client, world: &mut ServerWorld, ask: InnAsk) -> bool {
    match ask {
        InnAsk::Talk { mob } => super::talk::talk(client, world, mob),
        InnAsk::Accept(quest) => super::accept::accept(client, world, quest, true),
        InnAsk::TurnIn(quest) => super::turn_in::turn_in(client, world, quest, true),
        InnAsk::Abandon(quest) => {
            let saved = &mut client.inn.tutorial.saved;
            if !saved.book.abandon(quest) {
                return true;
            }
            saved.tracked = false;
            client.unsaved = true;
            tell_changed(client, quest)
        }
        InnAsk::Book => tell_book(client),
        InnAsk::Track(on) => track(client, on),
        InnAsk::BuyRoom(tier) => super::rooms::buy_room(client, world, tier),
    }
}

/// Follows the quest under way (in place of a town quest), or not: answered
/// with the whole book, and with the town quest followed if that changed.
fn track(client: &mut Client, on: bool) -> bool {
    let on = on && client.inn.tutorial.saved.book.taken.is_some();
    client.inn.tutorial.saved.tracked = on;
    client.unsaved = true;
    let town = &mut client.character.quests.tracked;
    if on && town.take().is_some() {
        let news = QuestNews::Tracked(None);
        if !client.link.send(&ServerMessage::Quest(news)) {
            return false;
        }
    }
    tell_book(client)
}
