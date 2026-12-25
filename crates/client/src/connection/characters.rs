//! The account's characters: what the server offers (`Characters`), played at
//! once for Play or shown for choosing (`common::CharacterSelect`), what the
//! player chooses there (`CharacterChoice`), and which servers this computer
//! has characters on, for Continue (`Preferences::played_on`, with a kept
//! login).

use bevy::prelude::*;
use shared::protocol::{CharacterId, ClientMessage, DiscordLink, ServerMessage};

use super::socket::Target;
use super::{Connecting, FromServer, OtherCharacter, ServerConnection, Welcomed};
use crate::common::{
    AccountDiscord, AccountEmail, CharacterChoice, CharacterRefused, CharacterSelect, ChosenServer,
    CurrentCharacter, MakingCharacter, PlayDifficulty, PlayFor, PlayableHere, Preferences, Session,
    WorldChanged,
};

/// What `Preferences::played_on` calls a server.
fn played_key(target: &Target) -> String {
    match target {
        #[cfg(not(target_arch = "wasm32"))]
        Target::Embedded => "built-in".into(),
        Target::Url { url, .. } => url.clone(),
    }
}

/// Notes whether this computer has a character on the server, changing the
/// preferences (and so saving them) only if that changes.
fn note_played(preferences: &mut Preferences, target: &Target, any: bool) {
    let key = played_key(target);
    if preferences.played_on.contains(&key) != any {
        if any {
            preferences.played_on.insert(key);
        } else {
            preferences.played_on.remove(&key);
        }
    }
}

/// Who to play at once from the server's first offer, if anyone: the character
/// being played when the connection was lost (owner), if they are still there;
/// else, for Continue, the one played last. `offered`: the latest played first.
fn at_once(
    offered: &[CharacterId],
    playing: Option<CharacterId>,
    play_for: PlayFor,
) -> Option<CharacterId> {
    match playing {
        Some(id) => offered.contains(&id).then_some(id),
        None if play_for == PlayFor::Latest => offered.first().copied(),
        None => None,
    }
}

/// Whether `now` is another character than the last one played, if there was one.
fn is_another(last: &CurrentCharacter, now: &CurrentCharacter) -> bool {
    *last != CurrentCharacter::default() && last != now
}

/// Takes what the server offers. The first offer after connecting may go
/// straight to a character (`at_once`): the one being played, on connecting
/// again, or for Continue the one played last. Anything else (Characters or
/// Connect, guests too, none to play, or an offer after one was deleted) shows
/// the screen (owner, 2026-11-13), as does an account that must link Discord
/// first (`DiscordLink::MustLink`, told before the offer, and kept by
/// `keep_discord_link`, which runs before this).
#[allow(clippy::too_many_arguments)]
pub(super) fn answer_characters(
    mut commands: Commands,
    mut from_server: MessageReader<FromServer>,
    connection: Res<ServerConnection>,
    mut connecting: ResMut<Connecting>,
    mut select: ResMut<CharacterSelect>,
    play_for: Res<PlayFor>,
    mut preferences: ResMut<Preferences>,
    mut making: ResMut<MakingCharacter>,
    mut refused: ResMut<CharacterRefused>,
    mut current: ResMut<CurrentCharacter>,
    discord: Res<AccountDiscord>,
    mut world_changed: MessageWriter<WorldChanged>,
) {
    let link_first = discord.0 == Some(DiscordLink::MustLink);
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::Characters {
                list,
                can_create,
                difficulties,
            } => {
                // What a new character may be.
                commands.insert_resource(PlayDifficulty {
                    current: None,
                    allowed: *difficulties,
                });
                let any = !list.is_empty();
                if preferences
                    .played_on
                    .contains(&played_key(&connecting.target))
                    != any
                {
                    note_played(&mut preferences, &connecting.target, any);
                }
                let first = !std::mem::replace(&mut connecting.offered, true);
                select.list = list.clone();
                select.can_create = *can_create;
                let offered: Vec<_> = select.sorted().iter().map(|c| c.summary.id).collect();
                match at_once(&offered, connecting.playing, *play_for) {
                    Some(id) if first && !link_first => {
                        connection.link.send(&ClientMessage::ChooseCharacter { id });
                        select.open = false;
                    }
                    _ => {
                        select.open = true;
                        select.reached = true;
                    }
                }
            }
            // Back to making it, nothing lost (owner, 2026-11-13).
            ServerMessage::CharacterRefused(reason) => {
                refused.0 = Some(reason.clone());
                making.0 = true;
            }
            ServerMessage::Welcome { character, .. } => {
                connecting.playing = *character;
                commands.trigger(Welcomed);
                let now = CurrentCharacter {
                    server: played_key(&connecting.target),
                    id: *character,
                };
                if is_another(&current, &now) {
                    commands.trigger(OtherCharacter);
                    // Known to them: other parts of the same world, perhaps.
                    world_changed.write(WorldChanged);
                }
                *current = now;
                if !preferences
                    .played_on
                    .contains(&played_key(&connecting.target))
                {
                    note_played(&mut preferences, &connecting.target, true);
                }
                select.open = false;
            }
            _ => {}
        }
    }
}

/// Acts on what the player chose on the screens for choosing and making
/// characters.
pub(super) fn choose_character(
    mut choices: MessageReader<CharacterChoice>,
    connection: Option<Res<ServerConnection>>,
    mut select: ResMut<CharacterSelect>,
    mut making: ResMut<MakingCharacter>,
    mut refused: ResMut<CharacterRefused>,
    mut session: ResMut<Session>,
) {
    for choice in choices.read() {
        let send = |message: ClientMessage| {
            if let Some(connection) = &connection {
                connection.link.send(&message);
            }
        };
        match *choice {
            CharacterChoice::Play(id) => {
                send(ClientMessage::ChooseCharacter { id });
                select.open = false;
            }
            CharacterChoice::Delete(id) => send(ClientMessage::DeleteCharacter { id }),
            CharacterChoice::New => {
                select.open = false;
                making.0 = true;
                refused.0 = None;
            }
            CharacterChoice::CancelNew if select.reached => {
                making.0 = false;
                select.open = true;
            }
            CharacterChoice::CancelNew | CharacterChoice::Cancel => {
                // Logging out hangs up, and starts these afresh.
                making.0 = false;
                select.open = false;
                *session = Session::AtStart;
            }
        }
    }
}

/// Whether Continue's server has a character of this player's to go back to,
/// for the startup menu: again whenever that may have changed. Only with a
/// login kept for it (or the built-in server, which has none): a guest, or an
/// account the server has forgotten, comes in through Characters (owner,
/// 2026-11-13).
pub(super) fn show_playable(
    chosen: Res<ChosenServer>,
    connecting: Res<Connecting>,
    preferences: Res<Preferences>,
    email: Res<AccountEmail>,
    mut playable: ResMut<PlayableHere>,
) {
    let changed = chosen.is_changed() || preferences.is_changed() || connecting.is_changed();
    // A login kept or forgotten changes the email shown.
    if !changed && !email.is_changed() {
        return;
    }
    let target = Target::choose(&chosen, connecting.environment);
    let here = preferences.played_on.contains(&played_key(&target)) && logged_in(&target);
    playable.set_if_neq(PlayableHere(here));
}

/// Whether Continue would be logged in on that server without asking.
fn logged_in(target: &Target) -> bool {
    match target {
        #[cfg(not(target_arch = "wasm32"))]
        Target::Embedded => true,
        Target::Url { .. } => super::saved_login::saved(target).is_some(),
    }
}

#[cfg(test)]
mod tests;
