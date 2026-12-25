//! When the loading screen takes all input: while starting (screens are still
//! being built, the startup menu not yet shown), and while it is up after
//! Play, but not at the startup menu, which takes what it wants, nor while
//! choosing or making a character or logging in, whose screens take it. While
//! the connection is lost in play, the system menu can be opened over it
//! (`system_menu`'s `over_loading`) and then takes it.

use bevy::prelude::*;

use crate::common::{CharacterSelect, LoadingStep, LoggingIn, MakingCharacter, Session};
use crate::system_menu::SystemMenu;

/// Where the screen takes the input (`PreUpdate`): what may be used over it
/// goes `.before` this.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TakesAllInput;

/// Whether the screen takes all input now.
pub fn takes_input(
    step: Res<LoadingStep>,
    session: Res<Session>,
    making: Res<MakingCharacter>,
    select: Res<CharacterSelect>,
    logging_in: Res<LoggingIn>,
    menu: Res<SystemMenu>,
) -> bool {
    *step == LoadingStep::Starting
        || *step != LoadingStep::Ready
            && session.is_playing()
            && !making.0
            && !select.open
            && !logging_in.shows()
            && !menu.is_open()
}
