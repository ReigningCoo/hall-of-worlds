//! The Way Inn's tutorial on the server (tutorial plan PR 2): Garrick
//! Tailor's quests (`shared::tutorial`), taken from him and handed in to him
//! in the player's inn instance, the cook's handout, the room chest filled,
//! the given spell written, rewards given, the marker over him, and deeds
//! raised wherever the thing a step names is done (`deed`). Progress is one
//! `TutorialBook` per character (`storage::TutorialSave`), not per planet.

mod accept;
mod ask;
mod chest;
mod deed;
mod dots;
mod follow;
mod gifts;
mod news;
mod rooms;
mod state;
mod story;
mod talk;
mod turn_in;
mod way_back;
mod welcome;

pub(crate) use ask::answer_inn;
pub(crate) use chest::own_chest;
pub(crate) use deed::deed;
pub(crate) use follow::follow_tutorial;
pub(crate) use state::TutorialState;
pub(crate) use story::ask_about_gates;
pub(crate) use welcome::read_note;

#[cfg(test)]
mod dots_tests;
#[cfg(test)]
mod story_tests;
#[cfg(test)]
mod tests;
