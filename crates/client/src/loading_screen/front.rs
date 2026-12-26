//! Whether the front of the game is on show: the startup menu, and the screens
//! before playing (logging in, choosing or making a character). The name then
//! keeps to the top of the window, and the Hall is behind it (`hall`). Once the
//! player has chosen who to play it is over, and the Hall is let go of.

use bevy::prelude::*;

use crate::common::{
    CharacterSelect, LoadingStep, LoggingIn, MakingCharacter, PlayFor, ServerStatus, Session,
};

/// The front of the game is on show.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct AtFront(pub bool);

/// What [`at_front`] goes by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Now {
    pub playing: bool,
    /// Logging in, choosing a character or making one.
    pub choosing: bool,
    /// Connecting for the screen of characters, not straight to play.
    pub to_choose: bool,
    /// The game itself is ready, or has refused.
    pub over: bool,
}

/// Whether the front is on show, `before` being whether it was a frame ago and
/// `was_choosing` whether one of its screens was up then.
pub(super) fn at_front(now: Now, before: bool, was_choosing: bool) -> bool {
    if !now.playing || now.choosing {
        return true;
    }
    // Between Characters and its screen it stays, rather than going and coming
    // back; once such a screen has gone, a character was chosen.
    before && now.to_choose && !was_choosing && !now.over
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_front(
    session: Res<Session>,
    logging_in: Res<LoggingIn>,
    select: Res<CharacterSelect>,
    making: Res<MakingCharacter>,
    play_for: Res<PlayFor>,
    step: Res<LoadingStep>,
    status: Res<ServerStatus>,
    mut front: ResMut<AtFront>,
    mut was_choosing: Local<bool>,
) {
    let now = Now {
        playing: session.is_playing(),
        choosing: logging_in.shows() || select.open || making.0,
        to_choose: *play_for == PlayFor::Choose,
        over: *step == LoadingStep::Ready || matches!(*status, ServerStatus::Refused(_)),
    };
    let is = at_front(now, front.0, *was_choosing);
    front.set_if_neq(AtFront(is));
    // Logging in is followed by the characters, so it doesn't count.
    *was_choosing = select.open || making.0;
}

#[cfg(test)]
mod tests;
