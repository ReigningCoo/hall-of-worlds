//! What a pet is worth (Claude's first guesses, to balance): its value in
//! copper by animal, before a shop's rates (`shared::trade`), so a horse is
//! asked about 45 silver, a hen about half a silver.

use crate::value::FINE_PER_COPPER;

/// Each animal sold and its worth in copper; any other `OTHER`.
pub(super) const WORTH: [(&str, u64); 24] = [
    ("horse", 3_000),
    ("donkey", 1_000),
    ("mule", 1_500),
    ("cattle", 2_000),
    ("highland_cattle", 2_000),
    ("water_buffalo", 2_000),
    ("yak", 2_000),
    ("dromedary", 2_500),
    ("bactrian_camel", 2_500),
    ("llama", 1_200),
    ("alpaca", 1_200),
    ("reindeer", 1_500),
    ("sheep", 300),
    ("goat", 300),
    ("pig", 400),
    ("rabbit", 40),
    ("chicken", 30),
    ("duck", 40),
    ("muscovy_duck", 40),
    ("goose", 80),
    ("turkey", 100),
    ("guineafowl", 50),
    ("pigeon", 20),
    ("quail", 15),
];

/// An animal missing from `WORTH`.
const OTHER: u64 = 100;

/// What a pet of `animal` (its key) is worth, in copper.
pub fn copper(animal: &str) -> u64 {
    (WORTH.iter())
        .find(|(key, _)| *key == animal)
        .map_or(OTHER, |&(_, copper)| copper)
}

/// The same in fine units (`shared::value`).
pub fn fine(animal: &str) -> u64 {
    copper(animal) * FINE_PER_COPPER
}
