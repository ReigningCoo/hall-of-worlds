//! A deed done (`shared::tutorial::Deed`): raised by the server wherever the
//! thing it names is confirmed, it moves the quest under way on when its
//! step waits for it, and the client is told.

use bevy::prelude::*;
use shared::tutorial::Deed;

use super::news::tell_changed;
use crate::connections::Client;

/// `deed` was done by `client`'s character: the step under way moves on if
/// it waits for it. `false` if the client has gone (callers that go on
/// anyway may ignore it: a gone client is noticed by the next send).
pub(crate) fn deed(client: &mut Client, deed: Deed) -> bool {
    let book = &mut client.inn.tutorial.saved.book;
    if !book.deed(&deed) {
        return true;
    }
    let Some(quest) = book.taken else {
        return true;
    };
    client.unsaved = true;
    debug!("{} moved tutorial quest {quest:?} on", client.in_log());
    tell_changed(client, quest)
}
