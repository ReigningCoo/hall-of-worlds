//! Castes (mob combat abilities plan PR 12): what a member of a hive is for,
//! and how its body differs from its race's: its size, its attributes and the
//! name its look goes by. A hive is a `Family` of one queen and the rest.

use serde::{Deserialize, Serialize};

use crate::creature::{CreatureKind, Size};
use crate::sheet::{Appearance, Attribute, Attributes, Trait};

/// What a member does for its hive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Caste {
    /// Forages and fetches; the most of a hive.
    Worker,
    /// Ranges out and finds things: small, quick and sharp-eyed.
    Scout,
    /// Guards and answers alarms: big-headed, strong and tough.
    Soldier,
    /// Lays the eggs and never leaves her chamber: the hive's heart.
    Queen,
}

impl Caste {
    /// In the order a look's choices list them (`sheet::Trait::Caste`).
    pub const ALL: [Self; 4] = [Self::Worker, Self::Scout, Self::Soldier, Self::Queen];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Worker => "Worker",
            Self::Scout => "Scout",
            Self::Soldier => "Soldier",
            Self::Queen => "Queen",
        }
    }

    /// Its circle on levels, from its race's: a queen a size bigger.
    pub fn size(self, race: Size) -> Size {
        match self {
            Self::Queen => race.stepped(1),
            _ => race,
        }
    }

    /// Each attribute as a percentage of its race's, by `Attribute::ALL`'s
    /// order (first guesses, to balance by playing).
    const fn shares(self) -> [u16; 9] {
        match self {
            Self::Worker => [100, 100, 100, 100, 100, 100, 100, 100, 100],
            Self::Scout => [80, 130, 80, 100, 140, 90, 100, 100, 100],
            Self::Soldier => [140, 90, 140, 80, 90, 130, 100, 80, 100],
            Self::Queen => [120, 50, 170, 120, 100, 150, 150, 100, 130],
        }
    }

    /// Attributes rolled for its race made this caste's.
    pub fn attributes(self, race: &Attributes) -> Attributes {
        let mut out = *race;
        for (which, share) in Attribute::ALL.into_iter().zip(self.shares()) {
            let value = u32::from(race.get(which)) * u32::from(share) / 100;
            out.set(which, value.clamp(1, u32::from(u16::MAX)) as u16);
        }
        out
    }
}

impl Caste {
    /// The caste a look shows (`sheet::Trait::Caste`), for a kind that has
    /// castes; drawing and words only, never rules (the server keeps each
    /// member's own).
    pub fn of_look(appearance: &Appearance, kind: CreatureKind) -> Option<Self> {
        let choice = appearance.choice(kind, Trait::Caste)?;
        Self::ALL
            .into_iter()
            .find(|caste| caste.name() == choice.name)
    }

    /// Marks a look with this caste.
    pub fn show_on(self, appearance: &mut Appearance) {
        let place = Self::ALL
            .iter()
            .position(|&caste| caste == self)
            .unwrap_or(0);
        appearance.0.insert(Trait::Caste, place as u8);
    }
}
