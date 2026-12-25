//! Answering what a client asks of the tutorial (`QuestAsk::Inn`), in turn
//! with the player's steps, as talking and handing in go by where they stand.

use shared::protocol::{InnAsk, QuestNews, ServerMessage};
use shared::tutorial::InnQuest;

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
            saved.stop_following(quest);
            client.unsaved = true;
            tell_changed(client, quest)
        }
        InnAsk::Book => tell_book(client),
        InnAsk::Track(quest) => track(client, quest),
        InnAsk::BuyRoom(tier) => super::rooms::buy_room(client, world, tier),
    }
}

/// Follows a quest under way (in place of a town quest), or none: answered
/// with the whole book, and with the town quest followed if that changed.
fn track(client: &mut Client, quest: Option<InnQuest>) -> bool {
    let saved = &mut client.inn.tutorial.saved;
    saved.followed = quest.filter(|&quest| saved.book.is_under_way(quest));
    let on = saved.followed.is_some();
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
