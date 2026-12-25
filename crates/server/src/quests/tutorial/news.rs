//! What the client is told of the tutorial: the whole book, one quest
//! changed, a refusal (`protocol::InnNews`).

use shared::protocol::{InnEntry, InnNews, QuestRefusal, QuestState, ServerMessage};
use shared::tutorial::{InnQuest, TutorialBook};

use crate::connections::Client;

/// One quest as the Quest Log shows it, as it stands in `book`.
pub(super) fn entry(book: &TutorialBook, quest: InnQuest) -> InnEntry {
    let state = match (book.is_under_way(quest), book.is_done(quest)) {
        (true, _) if book.can_turn_in(quest) => QuestState::Ready,
        (true, _) => QuestState::Taken,
        (false, true) => QuestState::Done,
        (false, false) => QuestState::Abandoned,
    };
    let counts = if book.taken == Some(quest) {
        book.counts.clone()
    } else {
        Vec::new()
    };
    InnEntry {
        quest,
        state,
        counts,
    }
}

/// Every quest taken or done (the welcome note left out), in the chain's
/// order.
pub(super) fn entries(book: &TutorialBook) -> Vec<InnEntry> {
    (InnQuest::ALL.into_iter())
        .filter(|quest| *quest != InnQuest::Welcome)
        .filter(|quest| book.is_under_way(*quest) || book.is_done(*quest))
        .map(|quest| entry(book, quest))
        .collect()
}

/// Sends `news`. `false` if the client has gone.
pub(super) fn tell(client: &Client, news: InnNews) -> bool {
    client
        .link
        .send(&ServerMessage::Quest(shared::protocol::QuestNews::Inn(
            news,
        )))
}

/// Tells the client the whole book. `false` if it has gone.
pub(super) fn tell_book(client: &mut Client) -> bool {
    client.inn.tutorial.told = true;
    let saved = &client.inn.tutorial.saved;
    let news = InnNews::Book {
        entries: entries(&saved.book),
        tracked: saved.followed,
    };
    // The rooms they have go with it (companions plan PR 6).
    tell(client, news) && tell(client, InnNews::Rooms(client.inn.tiers))
}

/// Tells the client how `quest` stands now.
pub(super) fn tell_changed(client: &Client, quest: InnQuest) -> bool {
    tell(
        client,
        InnNews::Changed(entry(&client.inn.tutorial.saved.book, quest)),
    )
}

/// Tells the client why something asked of `quest` wasn't done.
pub(super) fn refuse(client: &Client, quest: InnQuest, why: QuestRefusal) -> bool {
    tell(client, InnNews::Refused { quest, why })
}
