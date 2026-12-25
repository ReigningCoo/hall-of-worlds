//! Notes when the server says one is wanted (`ServerMessage::Tutorial`), in the
//! words of Garrick Tailor, The Way Inn's innkeeper, who has come to the
//! player's room (`tutorial.ftl`'s `inn-welcome-` and `inn-woke-`). After
//! their first deaths, a few words as they wake there (owner: he half
//! remembers them). On a new character's first arrival, his welcome: what it is, how to come back to it, and the things he
//! left in their chest. Closing it
//! tells the server (`ClientMessage::TutorialRead`), which takes his first
//! quest for them, and he leaves. See
//! `docs/context/client/tutorial.md`.

use bevy::prelude::*;
use shared::lang::Args;
use shared::protocol::{ClientMessage, ServerMessage, Tutorial};

use crate::common::{Abed, LoadingStep, Wording};
use crate::connection::{FromServer, ToServer};
use crate::dom::{Dom, Template, UiEvent, UiValue, document, top_strip};
use crate::html;

/// Notes for new players.
pub struct TutorialPlugin;

impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Waiting>()
            .add_systems(Startup, spawn_notes)
            // Shown the frame after it is heard: by then a player told in one go
            // of waking and of this is in their bed (`Abed`), and it waits.
            .add_systems(Update, (show_notes, hear_notes, close_notes).chain());
    }
}

/// Garrick's note: a requester over the game, closed by its button or a press
/// outside. Its paragraphs are filled in as it is shown.
static NOTES: Template = html!(
    "tutorial",
    r#"
<form id="tutorial">
  <dialog id="note" title="Garrick Tailor" depth="1" hidden>
    <p id="line_0" class="medium" width="420"></p>
    <p id="line_1" class="medium" width="420"></p>
    <p id="line_2" class="medium" width="420"></p>
    <p id="line_3" class="medium" width="420"></p>
    <p id="line_4" class="medium" width="420"></p>
    <footer>
      <button id="close" class="main"></button>
    </footer>
  </dialog>
</form>
"#
);

/// How many paragraphs the note has room for.
const MOST_LINES: usize = 5;

/// A note's paragraphs, then its button, as ids of `tutorial.ftl`.
fn words(note: Tutorial) -> (&'static [&'static str], &'static str) {
    match note {
        Tutorial::WayInn => (
            &[
                "inn-welcome-hello",
                "inn-welcome-inn",
                "inn-welcome-room",
                "inn-welcome-back",
                "inn-welcome-chest",
            ],
            "inn-welcome-close",
        ),
        Tutorial::FirstDeath => (
            &[
                "inn-welcome-start",
                "inn-woke-first-inn",
                "inn-woke-first-catch",
            ],
            "inn-woke-first-close",
        ),
        Tutorial::SecondDeath => (
            &["inn-woke-second", "inn-woke-second-catch"],
            "inn-woke-second-close",
        ),
        Tutorial::LaterDeath => (
            &["inn-woke-later", "inn-woke-later-downstairs"],
            "inn-woke-later-close",
        ),
    }
}

/// A note the server asked for, until the game takes input to show it, and
/// the one shown.
#[derive(Resource, Default)]
struct Waiting(Option<Tutorial>, Option<Tutorial>);

fn spawn_notes(mut commands: Commands) {
    commands.spawn(document(&NOTES)).insert(top_strip());
}

/// Keeps the note the server asks for.
fn hear_notes(mut from_server: MessageReader<FromServer>, mut waiting: ResMut<Waiting>) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Tutorial(note) = message {
            waiting.0 = Some(*note);
        }
    }
}

/// Shows a waiting note once the loading screen has gone and the player is
/// out of bed.
fn show_notes(
    step: Res<LoadingStep>,
    abed: Query<(), With<Abed>>,
    wording: Res<Wording>,
    mut waiting: ResMut<Waiting>,
    mut dom: Dom,
) {
    if *step != LoadingStep::Ready || !abed.is_empty() {
        return;
    }
    let Some(note) = waiting.0.take() else {
        return;
    };
    let (lines, close) = words(note);
    let text = |id: &str| wording.0.render(id, &Args::new()).unwrap_or_default();
    for at in 0..MOST_LINES {
        let id = format!("tutorial/line_{at}");
        dom.set_flag(&id, "hidden", at >= lines.len());
        dom.set_text(&id, lines.get(at).map_or(String::new(), |line| text(line)));
    }
    dom.set_text("tutorial/close", text(close));
    dom.set_flag("tutorial/note", "hidden", false);
    waiting.1 = Some(note);
}

/// Its button, or a press outside, closes it, and the server is told it
/// has been read.
fn close_notes(
    mut events: MessageReader<UiEvent>,
    mut waiting: ResMut<Waiting>,
    mut dom: Dom,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("tutorial", name) = event.id.parts() else {
            continue;
        };
        if matches!(
            (&event.value, name),
            (UiValue::Pressed, "close") | (UiValue::Dismissed, _)
        ) && let Some(note) = waiting.1.take()
        {
            dom.set_flag("tutorial/note", "hidden", true);
            to_server.write(ToServer(ClientMessage::TutorialRead(note)));
        }
    }
}

#[cfg(test)]
mod tests;
