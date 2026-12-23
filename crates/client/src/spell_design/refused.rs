//! The server refusing a change to the spellbook (`SpellbookRefused`): why,
//! as a notice. The panel checks the same rules first, so it is rarely seen.

use bevy::prelude::*;
use shared::protocol::ServerMessage;

use super::side::refusal_words;
use crate::connection::FromServer;
use crate::notices::Notify;

pub(super) fn tell_refused(
    mut from_server: MessageReader<FromServer>,
    mut notify: MessageWriter<Notify>,
) {
    for FromServer(message) in from_server.read() {
        let ServerMessage::SpellbookRefused(why) = message else {
            continue;
        };
        let words = refusal_words(*why);
        if !words.is_empty() {
            notify.write(Notify(words));
        }
    }
}
