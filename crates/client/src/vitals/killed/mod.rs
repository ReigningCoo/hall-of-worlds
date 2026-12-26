//! Being killed: a requester saying so, which blocks the game until its OK
//! is pressed (owner, 2026-11-07; nothing else of the game behind
//! it can be used, 2026-12-15). The server has already put the player in
//! their own bed at The Way Inn, whole again, and they get up once it is
//! closed (`waking.rs`); on Ironman it has deleted the character, and the
//! creation screen follows.

use bevy::prelude::*;
use shared::protocol::ServerMessage;

use crate::connection::FromServer;
use crate::dom::{Dom, Template, document};
use crate::html;
use crate::widgets::{ButtonPressed, UiId};

mod input;
mod waking;

pub(super) use input::take_input;
pub(super) use waking::{get_up, put_to_bed};

/// Written as markup, so its darkening is an element: the pointer is on it,
/// and no press goes past it to the game. With the system menu's own layer
/// (it blocks the game, not the menu); the Ironman one a layer higher, over
/// the creation screen that follows. A press outside the panel does nothing, and
/// Esc still opens the menu (`stays`).
static KILLED: Template = html!(
    "vitals.killed",
    r#"
<form id="killed">
  <dialog id="requester" title="Killed" depth="0" stays hidden>
    <p width="420">You have been killed, try again!</p>
    <footer>
      <button id="ok" class="main">OK</button>
    </footer>
  </dialog>
</form>
<form id="killed_for_good">
  <dialog id="requester" title="Killed" depth="1" stays hidden>
    <p width="420">
      You have been killed. On Ironman death is permanent: your character and
      everything they had are gone. Make a new one to play again.
    </p>
    <footer>
      <button id="ok" class="main">OK</button>
    </footer>
  </dialog>
</form>
"#
);

/// Which requester shows, by its form, and whether Enter has pressed its OK.
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub(super) struct Killed {
    pub shown: Option<&'static str>,
    pub ok_by_key: bool,
}

impl Killed {
    pub fn is_open(&self) -> bool {
        self.shown.is_some()
    }
}

pub(super) fn spawn_killed(mut commands: Commands) {
    commands.spawn(document(&KILLED));
}

/// Shows it when the server says the player was killed, and closes it on OK.
pub(super) fn show_killed(
    mut from_server: MessageReader<FromServer>,
    mut pressed: MessageReader<ButtonPressed>,
    ids: Query<&UiId>,
    mut killed: ResMut<Killed>,
    mut dom: Dom,
) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Killed { permanent } = message {
            let form = if *permanent {
                "killed_for_good"
            } else {
                "killed"
            };
            if let Some(old) = killed.shown.replace(form) {
                dom.set_flag(&format!("{old}/requester"), "hidden", true);
            }
            dom.set_flag(&format!("{form}/requester"), "hidden", false);
        }
    }
    let Some(form) = killed.shown else {
        pressed.clear();
        return;
    };
    let ok = |press: &ButtonPressed| ids.get(press.0).is_ok_and(|id| id.parts() == (form, "ok"));
    let by_key = std::mem::take(&mut killed.ok_by_key);
    if pressed.read().any(ok) || by_key {
        dom.set_flag(&format!("{form}/requester"), "hidden", true);
        killed.shown = None;
    }
}

#[cfg(test)]
mod tests;
