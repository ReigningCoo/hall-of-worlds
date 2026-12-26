//! Inscriptions: the runic language of lasting magic, written on places and
//! things (the endgame's rune magic, owner; `docs/context/endgame.md`). What
//! a row of runes says and where it breaks, what it is written in and how
//! long that lasts, the tools and time writing and erasing take, and each
//! rune's row of words for its tooltip. What a sentence does isn't here yet.
//!
//! See `docs/context/shared/inscription.md`.

mod address;
mod backing;
mod broken;
mod erasing;
mod life;
mod mark;
mod medium;
mod place;
mod reading;
mod row;
mod sentence;
mod strain;
mod way;
mod word;
mod writing_time;

pub use address::{ADDRESS_RUNES, Address, SPACE_AT};
pub use backing::Backing;
pub use broken::{Break, Why};
pub use erasing::{erasing_is_heard, erasing_ms, way_to_erase};
pub use life::Life;
pub use mark::{MOST_SETS, Mark};
pub use medium::{Inlay, Medium};
pub use place::{MOST_WORDS, Place, places};
pub use reading::{AREA_CELLS, Reading, Says, place_if_added, read};
pub use row::{RowLine, RuneRow, rune_row};
pub use sentence::Sentence;
pub use strain::Strain;
pub use way::{Found, Way, way_to_write};
pub use word::{Doing, Thing, Word};
pub use writing_time::rune_ms;

#[cfg(test)]
mod material_tests;
#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod row_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tool_tests;
