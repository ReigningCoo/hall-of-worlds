//! Breath (dragons plan PR 2): an area attack from the mouth that is neither
//! a blow nor a spell. Some of a kind have one (`breath_of`, rolled from the
//! creature's id and nothing else, so its colour says nothing of it): fire,
//! cold, steam or poison (`BreathKind`), doing what the spells' own effects
//! do. It is wound up for `WIND_UP_TICKS` with its way fixed from the first
//! (`Aim`), so whoever sees it coming can step out of it, then fills a cone
//! (`Cone`) as far as walls let it. It is resisted as spells are, and a held
//! shield shelters whoever faces it (`shelter`). Rules only: the server
//! chooses when, and lands it. Several heads are several mouths, each with a
//! breath of its own; from the air the cone slopes down. Numbers are first
//! guesses.

mod breather;
mod cone;
mod kind;
mod shelter;
mod way;

pub use breather::{
    Breather, RECOVER_TICKS, WAIT_TICKS, WIND_UP_TICKS, breath_attributes, breath_of, breather,
};
pub use cone::{Cone, ENDS};
pub use kind::BreathKind;
pub use shelter::sheltered;
pub use way::{Aim, Mouth, Way};

#[cfg(test)]
mod shelter_tests;
#[cfg(test)]
mod tests;
