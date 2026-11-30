//! `Ammo`: what is shot from a ranged weapon (ranged weapons plan PR 2), the
//! kind of item each is, its cells and weight, and how many come together.

use serde::{Deserialize, Serialize};

use crate::item::{ItemKind, Shape};

/// A sheaf of arrows: how many come together (owner, 2026-11-30).
pub const SHEAF: u32 = 24;

/// What a ranged weapon shoots. Thrown weapons (darts, clubs, javelins) are
/// their own ammunition, so have none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Ammo {
    /// For bows: a wooden shaft, fletched, with a head (`Head`).
    Arrow,
    /// For crossbows: shorter and heavier than an arrow.
    Bolt,
    /// For slings and bullet crossbows: a river stone.
    SlingStone,
    /// Fired clay balls; they shatter on anything hard.
    ClayShot,
    /// Cast lead "glandes": they deform on hard targets.
    LeadBullet,
    /// For blowguns: a thin splinter with a wad of kapok.
    BlowgunDart,
    /// For blowguns, for birds: small fired clay balls.
    ClayPellet,
    /// For spear-throwers: a light spear, fletched.
    SpearThrowerDart,
}

impl Ammo {
    pub const ALL: [Self; 8] = [
        Self::Arrow,
        Self::Bolt,
        Self::SlingStone,
        Self::ClayShot,
        Self::LeadBullet,
        Self::BlowgunDart,
        Self::ClayPellet,
        Self::SpearThrowerDart,
    ];

    /// The kind of item it is made as. Stones, clay shot and lead bullets are
    /// all Sling Shot, told apart by their forms.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Arrow => ItemKind::Arrow,
            Self::Bolt => ItemKind::CrossbowBolt,
            Self::SlingStone | Self::ClayShot | Self::LeadBullet => ItemKind::SlingShot,
            Self::BlowgunDart => ItemKind::BlowgunDart,
            Self::ClayPellet => ItemKind::ClayPellet,
            Self::SpearThrowerDart => ItemKind::SpearThrowerDart,
        }
    }

    /// The ammunition a kind of item may be, by weight, as it is rolled.
    pub fn of_kind(kind: ItemKind) -> &'static [(Self, u64)] {
        match kind {
            ItemKind::Arrow => &[(Self::Arrow, 1)],
            ItemKind::CrossbowBolt => &[(Self::Bolt, 1)],
            ItemKind::SlingShot => &[
                (Self::SlingStone, 5),
                (Self::ClayShot, 3),
                (Self::LeadBullet, 2),
            ],
            ItemKind::BlowgunDart => &[(Self::BlowgunDart, 1)],
            ItemKind::ClayPellet => &[(Self::ClayPellet, 1)],
            ItemKind::SpearThrowerDart => &[(Self::SpearThrowerDart, 1)],
            _ => &[],
        }
    }

    /// Its name, whole, before its head: "Arrow", "Sling Stone".
    pub const fn name(self) -> &'static str {
        match self {
            Self::Arrow => "Arrow",
            Self::Bolt => "Bolt",
            Self::SlingStone => "Sling Stone",
            Self::ClayShot => "Clay Shot",
            Self::LeadBullet => "Lead Bullet",
            Self::BlowgunDart => "Blowgun Dart",
            Self::ClayPellet => "Clay Pellet",
            Self::SpearThrowerDart => "Spear-thrower Dart",
        }
    }

    /// The word a damaged one is called by, if it can be damaged and still
    /// shot: shafts break, lead deforms. Stones don't, and clay shatters to
    /// nothing (the shooting rules, PR 4).
    pub const fn damaged_word(self) -> Option<&'static str> {
        match self {
            Self::Arrow | Self::Bolt | Self::BlowgunDart | Self::SpearThrowerDart => Some("Broken"),
            Self::LeadBullet => Some("Deformed"),
            Self::SlingStone | Self::ClayShot | Self::ClayPellet => None,
        }
    }

    /// Whether it has a head (`Head`): arrows and bolts.
    pub const fn has_head(self) -> bool {
        matches!(self, Self::Arrow | Self::Bolt)
    }

    /// Whether its shaft's wood is chosen: arrows, bolts and spear-thrower
    /// darts (a blowgun dart is a splinter of palm or bamboo).
    pub const fn has_shaft(self) -> bool {
        matches!(self, Self::Arrow | Self::Bolt | Self::SpearThrowerDart)
    }

    /// The cells one takes, whole or damaged: an arrow 75 cm long is 3 cells
    /// (25 cm each, as bows), a broken one 2; a bolt 2, broken 1; a
    /// spear-thrower dart of 1.6 m 6, broken 3; shot and blowgun darts 1.
    pub const fn shape(self, damaged: bool) -> Shape {
        let long = match (self, damaged) {
            (Self::Arrow, false) => 3,
            (Self::Arrow, true) | (Self::Bolt, false) => 2,
            (Self::SpearThrowerDart, false) => 6,
            (Self::SpearThrowerDart, true) => 3,
            _ => 1,
        };
        Shape::rectangle(1, long)
    }

    /// What one weighs whole, in grams (research's figures and estimates):
    /// war arrows 54 to 102 g, bolts 60 to 80, stones 40 to 150, glandes 28,
    /// blowgun darts under a gram, spear-thrower darts 120 to 270.
    pub const fn grams(self) -> u32 {
        match self {
            Self::Arrow => 70,
            Self::Bolt => 70,
            Self::SlingStone => 80,
            Self::ClayShot => 50,
            Self::LeadBullet => 28,
            Self::BlowgunDart => 1,
            Self::ClayPellet => 5,
            Self::SpearThrowerDart => 180,
        }
    }

    /// How many a shop sells together: a sheaf of arrows or bolts, a bag of
    /// shot or darts, a few spear-thrower darts.
    pub const fn bundle(self) -> u32 {
        match self {
            Self::Arrow | Self::Bolt => SHEAF,
            Self::SpearThrowerDart => 4,
            _ => 20,
        }
    }
}
