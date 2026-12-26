//! The choices for each trait a creature can differ by, for its kind: names, and the
//! colour each is drawn in where it is a colour. From the creature research
//! (`docs/context/research-creatures.md`). Choices are saved by place in the list, so
//! new ones go at the end.

use crate::creature::CreatureKind;
use crate::gender::Gender;

use super::Trait;
use super::livestock_coats::livestock_coat;
use super::markings::{Marks, markings_choices};
use super::wild_coats::wild_coat;

/// One choice for a trait: what it is called and, for a colour, its colour and
/// any pattern over it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: &'static str,
    /// Red, green and blue, 0 to 255: the main colour, what a body is drawn in.
    pub colour: Option<[u8; 3]>,
    pub pattern: Pattern,
    /// The one gender this choice is for, if only one has it (a drake's green
    /// head, a cock's hackles); `None` for any.
    pub gender: Option<Gender>,
}

impl Choice {
    /// The same choice, only for this gender.
    pub const fn only(self, gender: Gender) -> Choice {
        Choice {
            gender: Some(gender),
            ..self
        }
    }

    /// Whether a creature of this gender can have it.
    pub fn suits(&self, gender: Gender) -> bool {
        self.gender.is_none_or(|only| only == gender)
    }
}

/// What is over a colour: specks for pictures of it (the colour picker's swatches),
/// or markings on a body (`Trait::Markings`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pattern {
    Plain,
    /// Small spots of this colour.
    Speckled([u8; 3]),
    /// A second colour over parts of the body.
    Marked(Marks),
    /// Stripes of this colour across the coat (`Marks::brindle`).
    Brindle([u8; 3]),
}

pub(super) const fn colour(name: &'static str, rgb: [u8; 3]) -> Choice {
    Choice {
        name,
        colour: Some(rgb),
        pattern: Pattern::Plain,
        gender: None,
    }
}

const fn speckled(name: &'static str, rgb: [u8; 3], specks: [u8; 3]) -> Choice {
    Choice {
        name,
        colour: Some(rgb),
        pattern: Pattern::Speckled(specks),
        gender: None,
    }
}

pub(super) const fn brindled(name: &'static str, rgb: [u8; 3], stripes: [u8; 3]) -> Choice {
    Choice {
        name,
        colour: Some(rgb),
        pattern: Pattern::Brindle(stripes),
        gender: None,
    }
}

pub(super) const fn word(name: &'static str) -> Choice {
    Choice {
        name,
        colour: None,
        pattern: Pattern::Plain,
        gender: None,
    }
}

const HEIGHT: &[Choice] = &[
    word("Average"),
    word("Very short"),
    word("Short"),
    word("Tall"),
    word("Very tall"),
];

const HAIR: &[Choice] = &[
    colour("Black", [30, 26, 24]),
    colour("Brown", [92, 62, 40]),
    colour("Blonde", [214, 184, 120]),
    colour("Red", [150, 62, 34]),
    colour("Grey", [150, 148, 144]),
    colour("White", [232, 230, 224]),
];

/// People's skin: the first is a plain middle shade, as the bare body was drawn.
const SKIN: &[Choice] = &[
    colour("Medium", [199, 184, 163]),
    colour("Pale", [236, 214, 196]),
    colour("Light", [224, 190, 160]),
    colour("Tan", [190, 142, 104]),
    colour("Brown", [140, 96, 64]),
    colour("Dark", [86, 58, 40]),
];

const DWARF_SKIN: &[Choice] = &[
    colour("Ruddy", [206, 150, 124]),
    colour("Tan", [190, 142, 104]),
    colour("Brown", [140, 96, 64]),
    colour("Grey-brown", [140, 120, 104]),
];

const ELF_SKIN: &[Choice] = &[
    colour("Fair", [232, 210, 190]),
    colour("Pale", [240, 228, 218]),
    colour("Golden", [214, 180, 128]),
    colour("Tan", [190, 142, 104]),
    colour("Bark brown", [120, 88, 62]),
];

const DARK_ELF_SKIN: &[Choice] = &[
    colour("Ash grey", [128, 126, 130]),
    colour("Slate", [88, 92, 104]),
    colour("Dusky blue", [70, 78, 112]),
    colour("Black", [38, 36, 42]),
];

const BRONZE_SKIN: &[Choice] = &[
    colour("Bronze", [168, 112, 62]),
    colour("Brown", [120, 80, 52]),
    colour("Tan", [190, 142, 104]),
];

const SPIDER_CHITIN: &[Choice] = &[
    colour("Black", [30, 28, 32]),
    colour("Brown", [82, 60, 44]),
    colour("Purple", [72, 44, 88]),
];

/// A giant ant's chitin: a breed's colour (`behaviour::Breed::colour`).
const ANT_CHITIN: &[Choice] = &[
    colour("Black", [26, 24, 26]),
    colour("Red", [150, 46, 26]),
    colour("Brown", [92, 58, 34]),
    colour("Yellow", [180, 138, 52]),
];

/// A hive member's castes, in `behaviour::Caste::ALL`'s order: the colour is
/// unused (the shape is the caste's).
const CASTES: &[Choice] = &[
    colour("Worker", [0, 0, 0]),
    colour("Scout", [0, 0, 0]),
    colour("Soldier", [0, 0, 0]),
    colour("Queen", [0, 0, 0]),
];

const SCORPION_CHITIN: &[Choice] = &[
    colour("Black", [34, 30, 30]),
    colour("Red-brown", [112, 52, 34]),
    colour("Sand", [186, 158, 104]),
];

const ORC_SKIN: &[Choice] = &[
    colour("Grey-green", [120, 140, 104]),
    colour("Olive", [128, 128, 72]),
    colour("Grey", [128, 128, 124]),
    colour("Dark brown", [92, 66, 48]),
];

const GOBLIN_SKIN: &[Choice] = &[
    colour("Green", [112, 150, 72]),
    colour("Yellow-green", [160, 170, 80]),
    colour("Grey", [136, 136, 128]),
    colour("Ochre", [180, 140, 64]),
];

const KOBOLD_SKIN: &[Choice] = &[
    colour("Red-brown", [150, 82, 56]),
    colour("Rust", [176, 96, 48]),
    colour("Black", [52, 46, 44]),
    colour("Ochre", [180, 140, 64]),
    colour("Grey", [128, 124, 120]),
];

const LIZARD_SKIN: &[Choice] = &[
    colour("Green", [88, 132, 72]),
    colour("Grey-green", [112, 132, 108]),
    colour("Brown", [120, 92, 60]),
    colour("Olive", [120, 120, 64]),
];

const HORSE_COAT: &[Choice] = &[
    colour("Bay", [120, 66, 36]),
    colour("Black", [36, 32, 30]),
    colour("Chestnut", [150, 80, 40]),
    colour("Grey", [160, 158, 152]),
    colour("White", [234, 232, 226]),
];

const WOLF_COAT: &[Choice] = &[
    colour("Grey", [136, 132, 126]),
    colour("White", [226, 224, 218]),
    colour("Black", [42, 40, 40]),
    colour("Brown", [104, 78, 56]),
    colour("Tan", [168, 132, 92]),
];

const BULL_COAT: &[Choice] = &[
    colour("Brown", [104, 70, 46]),
    colour("Black", [40, 34, 32]),
    colour("Red-brown", [130, 64, 40]),
    colour("Grey", [128, 124, 118]),
];

const HEN_FEATHERS: &[Choice] = &[
    colour("Brown", [128, 84, 52]),
    colour("Black", [36, 34, 34]),
    speckled("Speckled", [214, 206, 192], [52, 46, 42]),
    colour("White", [240, 238, 232]),
];

const BIRD_FEATHERS: &[Choice] = &[
    colour("White", [242, 242, 238]),
    colour("Brown", [128, 84, 52]),
    colour("Grey", [150, 150, 152]),
    colour("Black", [40, 40, 44]),
    colour("Red", [176, 52, 40]),
    colour("Blue", [64, 96, 168]),
];

impl Trait {
    /// The places of the choices a creature of this kind and gender may have
    /// for this trait, in order.
    pub fn suiting(self, kind: CreatureKind, gender: Gender) -> Vec<u8> {
        let choices = self.choices_for(kind).iter().enumerate();
        choices
            .filter(|(_, choice)| choice.suits(gender))
            .map(|(place, _)| place as u8)
            .collect()
    }

    /// The choices a creature of this kind has for this trait, in order (some
    /// perhaps only for one gender: `Choice::gender`).
    pub fn choices_for(self, kind: CreatureKind) -> &'static [Choice] {
        use CreatureKind::{
            Birdfolk, Drider, Dwarf, Elf, GiantAnt, GiantScorpion, GiantSpider, Goblin, Kobold,
            Lizardfolk, Minotaur, Orc, ScorpionMan, Wolf,
        };
        match self {
            Self::Height => HEIGHT,
            Self::HairStyle => super::hair::style_choices(kind),
            Self::Beard => super::hair::beard_choices(kind),
            Self::HairColour => HAIR,
            Self::SkinShade => match kind {
                Dwarf => DWARF_SKIN,
                Elf => ELF_SKIN,
                Drider => DARK_ELF_SKIN,
                ScorpionMan => BRONZE_SKIN,
                Orc => ORC_SKIN,
                Goblin => GOBLIN_SKIN,
                Kobold => KOBOLD_SKIN,
                Lizardfolk => LIZARD_SKIN,
                _ => SKIN,
            },
            Self::CoatColour => {
                (livestock_coat(kind).or_else(|| wild_coat(kind))).unwrap_or(match kind {
                    Drider | GiantSpider => SPIDER_CHITIN,
                    GiantAnt => ANT_CHITIN,
                    ScorpionMan | GiantScorpion => SCORPION_CHITIN,
                    Wolf => WOLF_COAT,
                    Minotaur => BULL_COAT,
                    _ => HORSE_COAT,
                })
            }
            Self::FeatherColour => match kind {
                Birdfolk => BIRD_FEATHERS,
                _ => super::bird_looks::bird_feathers(kind).unwrap_or(HEN_FEATHERS),
            },
            Self::Markings => markings_choices(kind),
            Self::Form => super::dragon_forms::dragon_forms(kind),
            Self::Caste => match kind {
                GiantAnt => CASTES,
                _ => &[],
            },
        }
    }
}
