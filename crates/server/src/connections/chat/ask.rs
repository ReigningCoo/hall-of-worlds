//! Checking a chat line as it arrives, and queueing it to be delivered.

use bevy::prelude::*;
use shared::chat::{self, ChatAsk, ChatLine, SystemLine};
use shared::protocol::ServerMessage;
use shared::role::{BANNED, MODERATED};

use super::{Kind, Queued};
use crate::ServerWorld;
use crate::accounts::Accounts;
use crate::connections::Client;

/// Checks a line and queues it, or tells the speaker why not (a claim is
/// tried at once). `false` if the client has gone.
pub(in crate::connections) fn ask_chat(
    client: &mut Client,
    ask: ChatAsk,
    world: &ServerWorld,
    accounts: &mut Accounts,
) -> bool {
    let (kind, text) = match ask {
        ChatAsk::Say(text) => (Kind::Say, text),
        ChatAsk::Me(text) => (Kind::Me, text),
        ChatAsk::Tell { to, text } => (Kind::Tell(to), text),
        ChatAsk::Group(text) => (Kind::Group, text),
        // Slowed as any line is, so codes can't be tried quickly.
        ChatAsk::Claim(code) => {
            return match client.chat.rate.allow(world.action_clock.ticks()) {
                true => super::claim::claim(client, &code, accounts),
                false => tell(client, SystemLine::TooFast),
            };
        }
    };
    let text = chat::clean(&text);
    if text.is_empty() {
        return true;
    }
    let role = client.badge().id;
    if role.is(MODERATED) || role.is(BANNED) {
        return tell(client, SystemLine::NotAllowed);
    }
    // Counted before anything is read in it, so a refused line counts too.
    if !client.chat.rate.allow(world.action_clock.ticks()) {
        return tell(client, SystemLine::TooFast);
    }
    if !chat::fits(&text) {
        return tell(client, SystemLine::TooLong);
    }
    let Some((text, items)) = super::items::snapshot(client, &text) else {
        return tell(client, SystemLine::NotCarried);
    };
    let account = client
        .account
        .map(|id| id.0.to_string())
        .unwrap_or_default();
    debug!("{} (account {account}) sent a chat line", client.in_log());
    client.chat.queued.push(Queued { kind, text, items });
    true
}

/// Tells the client one of the server's own lines: `false` if it has gone.
pub(super) fn tell(client: &Client, line: SystemLine) -> bool {
    let line = ChatLine::system(line);
    client.link.send(&ServerMessage::Chat(line))
}
