//! The wilderness's natives (Bestiary plan PR 1): wild and monster kinds that
//! aren't the livestock table's wild forms or feral herds (`natives.ron`:
//! wolves, centaur herds, scorpion men, birdfolk), each row a kind with its
//! biomes, warmth, place, rarity and pack size. `wild_shares` weighs them as
//! it does wild forms.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::climate::Biome;
use crate::creature::CreatureKind;
use crate::livestock::{Place, Rarity, Warmth};

const BUILT_IN: &str = include_str!("natives.ron");

/// One row: where a native kind lives and how many go together.
#[derive(Clone, Debug, Deserialize)]
pub(super) struct Native {
    pub kind: CreatureKind,
    pub biomes: Vec<Biome>,
    #[serde(default)]
    pub warmth: Warmth,
    #[serde(default)]
    pub place: Place,
    pub rarity: Rarity,
    /// Its weight as a share of its rarity's, in percent (100 unless given).
    #[serde(default = "whole")]
    pub percent: u64,
    /// How many grown ones go together, fewest and most.
    pub pack: (u64, u64),
    /// A placed band variant of its race (`"bandits"`), each pack its own band.
    #[serde(default)]
    pub band: Option<String>,
}

fn whole() -> u64 {
    100
}

static NATIVES: LazyLock<Vec<Native>> = LazyLock::new(|| {
    let rows: Vec<Native> =
        ron::from_str(BUILT_IN).unwrap_or_else(|error| panic!("the built-in natives: {error}"));
    for row in &rows {
        let (fewest, most) = row.pack;
        assert!(
            1 <= fewest && fewest <= most,
            "natives' {:?} pack {fewest} to {most}",
            row.kind
        );
        assert!(
            !row.biomes.is_empty(),
            "natives' {:?} has no biomes",
            row.kind
        );
    }
    rows
});

/// Every native row, in the table's order.
pub(super) fn natives() -> &'static [Native] {
    &NATIVES
}
