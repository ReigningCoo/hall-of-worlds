//! Bandit camps' names (Bestiary plan PR 4, Claude's first words): named for
//! the band, as outlaws name themselves, "Red Hand Camp" or "Camp of the Red
//! Hand". Changing a list renames every camp (golden test).

use crate::rng::Rng;

/// The first word of a band's name.
const FIRSTS: &[&str] = &[
    "Red", "Black", "Grey", "Crooked", "Rusty", "Broken", "Bloody", "Silent", "Mad", "Gallows",
    "Hollow", "Grim", "Iron", "Ragged", "Howling", "Last", "Burnt", "Lean", "Sly", "Cold",
];

/// The second word of a band's name.
const SECONDS: &[&str] = &[
    "Hand", "Knife", "Dog", "Crow", "Fox", "Boot", "Hood", "Fang", "Brand", "Mask", "Rope", "Coin",
    "Wolf", "Blade", "Claw", "Thorn", "Jack", "Rat", "Shadow", "Spur",
];

/// Of each 100 camps' names, how many are "Camp of the ...".
const CAMP_OF_PERCENT: u64 = 40;

/// A camp's name from its own sequence.
pub(super) fn camp_name(rng: &mut Rng) -> String {
    let first = FIRSTS[rng.range_u64(0, FIRSTS.len() as u64) as usize];
    let second = SECONDS[rng.range_u64(0, SECONDS.len() as u64) as usize];
    if rng.range_u64(0, 100) < CAMP_OF_PERCENT {
        format!("Camp of the {first} {second}")
    } else {
        format!("{first} {second} Camp")
    }
}

#[cfg(test)]
#[path = "camp_tests.rs"]
mod tests;
