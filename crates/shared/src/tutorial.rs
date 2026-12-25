//! The Way Inn's tutorial, told as quests from Garrick Tailor, the
//! innkeeper (`docs/context/shared/tutorial.md`): a fixed chain, the same for
//! every character, each quest teaching one thing and ending with the player
//! out in the world.
//!
//! Unlike town quests (`shared::quest`), nothing here is generated: the chain
//! is data (`InnQuest::chapter`), its giver is a mob by its occupation
//! (`mob::Occupation`), not a door, and a character's progress is one
//! `TutorialBook` kept on the character, not per planet. The server raises a
//! `Deed` wherever the thing it names is done; the book moves the quest under
//! way on when it matches. The client words everything from `tutorial.ftl`.

mod book;
mod chapter;
mod deed;
mod gift;
mod quest;
mod spell;

pub use book::{TutorialBook, TutorialStage};
pub use chapter::{Chapter, Handout, TutorialStep};
pub use deed::{Deed, Whose};
pub use gift::Gift;
pub use quest::InnQuest;
pub use spell::given_spell;

/// The dish the cooking quest teaches: its key in `cooking::dishes`. Egg
/// Drop Soup rather than a Boiled Egg, whose recipe asks for 10 ml of water
/// where the Cooking panel adds water a 100 ml bottle at a time.
pub const TUTORIAL_DISH: &str = "egg_drop_soup";

/// How near (cells, any way: the larger of the two) the player must be to
/// talk to one of the inn's folk: the client walks into it first.
pub const TALK_CELLS: i64 = 2;
/// How near the server asks for: a step more, as the folk walk about, and may
/// have taken one the client hasn't heard of yet.
pub const TALK_CELLS_ALLOWED: i64 = TALK_CELLS + 1;

#[cfg(test)]
mod tests;
