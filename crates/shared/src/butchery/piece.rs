//! `Piece`: what one part of a corpse is, how hard it is to take, and the
//! qualities it can come in.

use serde::{Deserialize, Serialize};

use crate::item::Quality;
use crate::livestock::{Carcass, Parts, organ_requirement};

/// One part of a corpse. Organs, fats and other parts by their key in
/// `livestock::Parts`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Piece {
    /// A cut of its meat, named by the quality it is taken at.
    Meat,
    /// Its hide or pelt (a young one's finer skin).
    Hide,
    Organ(String),
    Fat(String),
    Other(String),
}

/// The Butchery percent each other part asks (first guesses): the big and
/// rough easiest, the fine and fiddly hardest. Any not listed asks
/// `OTHER_REQUIREMENT`.
const OTHER_REQUIREMENTS: [(&str, u8); 12] = [
    ("bones", 0),
    ("feathers", 5),
    ("hair", 10),
    ("hooves", 10),
    ("fleece", 15),
    ("horn", 20),
    ("antlers", 20),
    ("tusks", 20),
    ("fangs", 20),
    ("down", 25),
    ("sinew", 30),
    ("dragon_scales", 50),
];
const OTHER_REQUIREMENT: u8 = 20;

/// Meat: anyone can hack off a cut, and skill makes it a better one.
const MEAT_REQUIREMENT: u8 = 0;
/// A grown animal's hide, the easiest after meat; a young one's is thinner.
const HIDE_REQUIREMENT: u8 = 5;
const YOUNG_HIDE_REQUIREMENT: u8 = 15;
/// Every fat is cut away whole fairly easily.
const FAT_REQUIREMENT: u8 = 15;

impl Piece {
    /// The Butchery percent needed to take it whole. Organs by their base
    /// percent (`livestock::organ_requirement`); one not in the table asks
    /// the most.
    pub fn requirement(&self, young: bool) -> u8 {
        match self {
            Self::Meat => MEAT_REQUIREMENT,
            Self::Hide if young => YOUNG_HIDE_REQUIREMENT,
            Self::Hide => HIDE_REQUIREMENT,
            Self::Fat(_) => FAT_REQUIREMENT,
            Self::Organ(key) => Parts::built_in()
                .organs
                .iter()
                .find(|organ| organ.key == *key)
                .map_or(100, |organ| organ_requirement(organ.base, organ.stone)),
            Self::Other(key) => OTHER_REQUIREMENTS
                .iter()
                .find(|(other, _)| other == key)
                .map_or(OTHER_REQUIREMENT, |&(_, asked)| asked),
        }
    }

    /// The worst and best it can come in from this animal: meat as its cut
    /// table has names for (a young one's from `Meat::young_lowest`), a hide
    /// as the table says, anything else Poor to Legendary.
    pub fn range(&self, animal: &Carcass, young: bool) -> (Quality, Quality) {
        let all = (Quality::Poor, Quality::Legendary);
        match self {
            Self::Meat => {
                let mut qualities = animal.meat.cuts.qualities();
                let lowest = qualities.next().unwrap_or(Quality::Common);
                let highest = animal.meat.cuts.qualities().last().unwrap_or(lowest);
                let lowest = if young {
                    animal.meat.young_lowest().unwrap_or(lowest)
                } else {
                    lowest
                };
                (lowest, highest)
            }
            Self::Hide => match animal.hide {
                Some(hide) => match (&hide.young, young) {
                    (Some(skin), true) => (skin.lowest, skin.highest),
                    _ => (hide.lowest, hide.highest),
                },
                None => all,
            },
            Self::Organ(_) | Self::Fat(_) | Self::Other(_) => all,
        }
    }

    /// Whether it is a cut of meat (food) rather than another part.
    pub fn is_meat(&self) -> bool {
        matches!(self, Self::Meat)
    }
}
