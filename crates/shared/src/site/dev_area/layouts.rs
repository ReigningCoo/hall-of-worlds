//! What can fill a Dev Area: the plain layouts, a biome's wild land, or a
//! kind of poi's site, and their names for lists and for typing.

use serde::{Deserialize, Serialize};

use crate::climate::Biome;
use crate::poi::PoiKind;

/// What fills an area inside its walls.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum DevLayout {
    /// Open ground.
    #[default]
    Empty,
    /// Deep water up the middle, two cells wide, with a gap at each end: it
    /// can be seen across but not walked.
    Moat,
    /// The same of wall: nothing can be seen through it.
    Cover,
    /// A whole tavern with inn bedrooms, to see the tavern furniture
    /// together (`tavern.rs`).
    Tavern,
    /// The wilderness's ground, grass and trees as they grow in this biome.
    Biome(Biome),
    /// The ground floor of this kind of poi's site, as its generator makes it
    /// (no stairs), in the middle; cut off where it is bigger than the area.
    Building(PoiKind),
    /// Pools of each liquid side by side, west to east (`LIQUIDS`), with
    /// ground between: for checking their looks and rules. Last, so older
    /// layouts keep their numbers when sent.
    Liquids,
}

/// The liquids a `Liquids` area has pools of, west to east.
pub const LIQUIDS: [crate::dungeon::Cell; 5] = {
    use crate::dungeon::Cell;
    [
        Cell::Water,
        Cell::Shallows,
        Cell::MurkyWater,
        Cell::Mud,
        Cell::Lava,
    ]
};

impl DevLayout {
    pub const PLAIN: [Self; 4] = [Self::Empty, Self::Moat, Self::Cover, Self::Liquids];

    /// Every layout, in the order lists show them: the plain ones, the
    /// Tavern, the biomes, then every kind of poi.
    pub fn all() -> Vec<Self> {
        let biomes = Biome::ALL.into_iter().map(Self::Biome);
        let kinds = PoiKind::ALL.into_iter().map(Self::Building);
        (Self::PLAIN.into_iter())
            .chain([Self::Tavern])
            .chain(biomes)
            .chain(kinds)
            .collect()
    }

    /// Its name in lists: "Empty", "Boreal Forest", "Stone Tower".
    pub fn name(self) -> String {
        match self {
            Self::Empty => "Empty".into(),
            Self::Moat => "Moat".into(),
            Self::Cover => "Cover".into(),
            Self::Tavern => "Tavern".into(),
            Self::Liquids => "Liquids".into(),
            Self::Biome(biome) => words(&format!("{biome:?}")),
            Self::Building(kind) => words(&format!("{kind:?}")),
        }
    }

    /// The one named so, in any case, with or without spaces.
    pub fn named(name: &str) -> Option<Self> {
        let squashed = |text: &str| text.replace([' ', '_', '-'], "").to_lowercase();
        let wanted = squashed(name);
        Self::all()
            .into_iter()
            .find(|layout| squashed(&layout.name()) == wanted)
    }

    /// One number for each layout, for `DevArea::key`.
    pub(super) fn number(self) -> i64 {
        match self {
            Self::Empty => 0,
            Self::Moat => 1,
            Self::Cover => 2,
            Self::Tavern => 3,
            Self::Liquids => 4,
            Self::Biome(biome) => 100 + biome as i64,
            Self::Building(kind) => 1000 + kind as i64,
        }
    }
}

/// A name in CamelCase as words: "BorealForest" to "Boreal Forest".
fn words(camel: &str) -> String {
    let mut name = String::new();
    for letter in camel.chars() {
        if letter.is_uppercase() && !name.is_empty() {
            name.push(' ');
        }
        name.push(letter);
    }
    name
}
