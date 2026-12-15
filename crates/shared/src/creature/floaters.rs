//! Floating eyes (Bestiary plan PR 16): a leathery ball hovering about a metre
//! off the ground round one great eye (`body::Plan::Floating`), drifting
//! slowly. Weak in body, strong in mind: its gaze holds still whoever it
//! looks at (`spell::gaze`), and only a small toothed mouth under its eye
//! bites. Attributes and weights are first guesses.

use super::bodies::{SKIN, part};
use super::guesses::PERSON;
use super::{BodyPart, CreatureDef, Location, Size};
use crate::sheet::{Attributes, Trait};

/// One ball, wearing nothing.
const ORB_BODY: [BodyPart; 1] = [part(Location::Torso, SKIN)];

/// A floating eye (about 70 cm across and 30 kg).
pub(super) const FLOATING_EYE: CreatureDef = CreatureDef {
    name: "Floating eye",
    weight: 30_000,
    size: Size::Small,
    inventory: (1, 1),
    body: &ORB_BODY,
    speed: 70,
    uses_stairs: true,
    playable: false,
    attributes: Attributes {
        strength: 40,
        agility: 60,
        toughness: 90,
        intellect: 70,
        perception: 160,
        will: 150,
        ..PERSON
    },
    bonus_set: &[],
    skills: &[],
    abilities: &[],
    looks: &[Trait::CoatColour],
};

impl super::CreatureKind {
    /// Whether its gaze holds whoever it looks at still (`spell::gaze`).
    pub const fn gazes(self) -> bool {
        matches!(self, Self::FloatingEye)
    }
}
