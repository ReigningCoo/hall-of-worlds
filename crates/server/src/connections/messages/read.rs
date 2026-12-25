//! Reading what a client has sent: only so much of it a tick, the rest on the
//! ticks after, so no client's messages hold up the game for everyone.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use crate::accounts::Accounts;
use crate::connections::playtime::shows_activity;
use crate::connections::{Client, Phase, answer};
use crate::oidc::Logins;
use crate::{ServerOptions, ServerWorld};

/// How much of one client's messages a tick answers, by `effort`: some 640
/// moves a second, or 80 of what takes most answering.
const EFFORT_A_TICK: u32 = 32;

/// How much answering a message takes: more for what is answered with
/// everything carried or the whole sheet, looks for a login or makes quests.
fn effort(message: &ClientMessage) -> u32 {
    match message {
        ClientMessage::Login(_)
        | ClientMessage::FinishLogin(_)
        | ClientMessage::LinkDiscord { .. }
        | ClientMessage::ChooseCharacter { .. }
        | ClientMessage::CreateCharacter(_)
        | ClientMessage::DeleteCharacter { .. }
        | ClientMessage::DropItem { .. }
        | ClientMessage::TakeFromGround { .. }
        | ClientMessage::WearFromGround { .. }
        | ClientMessage::BinFromGround { .. }
        | ClientMessage::StackFromGround { .. }
        | ClientMessage::MoveItem { .. }
        | ClientMessage::StackItem { .. }
        | ClientMessage::SortGrid { .. }
        | ClientMessage::LockItem { .. }
        | ClientMessage::FromStack { .. }
        | ClientMessage::PartOfStack { .. }
        | ClientMessage::GiveItem { .. }
        | ClientMessage::WearItem { .. }
        | ClientMessage::TieBag { .. }
        | ClientMessage::BinItem { .. }
        | ClientMessage::Coat { .. }
        | ClientMessage::Salt { .. }
        | ClientMessage::Yeast(_)
        | ClientMessage::Companion(_)
        | ClientMessage::Recipe(_)
        | ClientMessage::Spellbook(_)
        | ClientMessage::LookUpItems(_)
        | ClientMessage::Quest(_)
        | ClientMessage::Role(_) => 8,
        // Few are ever sent by hand, and most go in a log.
        _ if message.dev_tool().is_some() => 8,
        _ => 1,
    }
}

/// Answers what has arrived from a client, as much as a tick does. `false` if
/// it has gone or should.
pub(super) fn read_messages(
    client: &mut Client,
    world: &mut ServerWorld,
    accounts: &mut Accounts,
    options: &ServerOptions,
    logins: Option<&Logins>,
) -> bool {
    let mut left = EFFORT_A_TICK;
    loop {
        let message = match client.link.receive() {
            Ok(Some(message)) => message,
            Ok(None) => return true,
            Err(error) => {
                info!("A client left ({error:?})");
                return false;
            }
        };
        let now = world.action_clock.ticks();
        client.login.heard(now);
        if shows_activity(&message) {
            client.activity.did_something(now);
        }
        // The embedded server's own player holds up only themself.
        if !client.host {
            left = left.saturating_sub(effort(&message));
        }
        if !answer(client, message, world, accounts, options, logins) {
            return false;
        }
        // The rest once it has been welcomed, or next tick.
        if client.phase == Phase::Joining || left == 0 {
            return true;
        }
    }
}

#[cfg(test)]
mod tests;
