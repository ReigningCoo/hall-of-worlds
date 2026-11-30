//! Ammunition's, its belt holders' and the spanning tools' rows of the table of
//! kinds (`def.rs`, ranged weapons plan PR 2). Ammunition is counted, its form
//! saying its make, name, cells and weight (`shared::ranged::AmmoForm`): these
//! are only for one without. Holders take only their ammunition, limited by
//! weight to about what the research says they held.

use super::item_def::{bag, plain};
use super::{ItemDef, ItemKind, Shape};

/// A holder's grid: as many stacks as heads or makes a shooter keeps apart.
const QUIVER_GRID: (u8, u8) = (4, 3);
const CASE_GRID: (u8, u8) = (4, 2);
const POUCH_GRID: (u8, u8) = (4, 2);

/// A whole one of this ammunition, counted.
const fn ammo(ammo: crate::ranged::Ammo) -> ItemDef {
    plain(ammo.name(), ammo.grams(), ammo.shape(false)).counted()
}

impl ItemKind {
    /// Whether it is ammunition (`shared::ranged::Ammo`).
    pub const fn is_ammo(self) -> bool {
        matches!(
            self,
            Self::Arrow
                | Self::CrossbowBolt
                | Self::SlingShot
                | Self::BlowgunDart
                | Self::ClayPellet
                | Self::SpearThrowerDart
        )
    }

    /// Ammunition, its holders or a spanning tool: the rows in this file.
    pub(super) const fn is_ammo_gear(self) -> bool {
        self.is_ammo() || self.is_ammo_holder() || self.is_spanning_tool()
    }

    /// Whether it is a belt holder for ammunition.
    pub const fn is_ammo_holder(self) -> bool {
        matches!(self, Self::Quiver | Self::BoltCase | Self::ShotPouch)
    }

    /// Whether it is a crossbow's spanning tool.
    pub const fn is_spanning_tool(self) -> bool {
        matches!(
            self,
            Self::BeltHook | Self::GoatsFoot | Self::Windlass | Self::Cranequin
        )
    }

    /// How much work each is beside the usual (`ItemDef::make_percent`):
    /// ammunition is made by the dozen, an arrow a little over a minute.
    pub(super) const fn ammo_make_percent(self) -> u64 {
        match self {
            Self::Arrow | Self::CrossbowBolt => 2,
            Self::SpearThrowerDart => 5,
            Self::SlingShot | Self::BlowgunDart | Self::ClayPellet => 1,
            Self::Quiver | Self::BoltCase | Self::ShotPouch => 75,
            Self::BeltHook => 50,
            Self::GoatsFoot => 150,
            _ => 300,
        }
    }

    pub(super) const fn ammo_def(self) -> ItemDef {
        use crate::ranged::Ammo;
        match self {
            Self::Arrow => ammo(Ammo::Arrow),
            Self::CrossbowBolt => plain("Crossbow Bolt", 70, Shape::rectangle(1, 2)).counted(),
            Self::SlingShot => plain("Sling Shot", 80, Shape::rectangle(1, 1)).counted(),
            Self::BlowgunDart => ammo(Ammo::BlowgunDart),
            Self::ClayPellet => ammo(Ammo::ClayPellet),
            Self::SpearThrowerDart => ammo(Ammo::SpearThrowerDart),
            // A sheaf or so: about 34 arrows of 70 g.
            Self::Quiver => bag(
                "Quiver",
                300,
                Shape::rectangle(2, 3),
                QUIVER_GRID,
                Some(2400),
                None,
            )
            .holding(&[ItemKind::Arrow]),
            // Up to 50 bolts (research: the Wei's).
            Self::BoltCase => bag(
                "Bolt Case",
                400,
                Shape::rectangle(2, 2),
                CASE_GRID,
                Some(3500),
                None,
            )
            .holding(&[ItemKind::CrossbowBolt]),
            // About 30 stones, more lead; blowgun darts and pellets too.
            Self::ShotPouch => bag(
                "Shot Pouch",
                120,
                Shape::rectangle(2, 1),
                POUCH_GRID,
                Some(2500),
                None,
            )
            .holding(&[
                ItemKind::SlingShot,
                ItemKind::BlowgunDart,
                ItemKind::ClayPellet,
            ]),
            // Spanning tools: on the belt, never held (weights first guesses).
            Self::BeltHook => plain("Belt Hook", 300, Shape::rectangle(1, 1)).belt_tool(),
            Self::GoatsFoot => plain("Goat's Foot", 1500, Shape::rectangle(1, 3)).belt_tool(),
            Self::Windlass => plain("Windlass", 3000, Shape::rectangle(2, 2)).belt_tool(),
            _ => plain("Cranequin", 3500, Shape::rectangle(2, 2)).belt_tool(),
        }
    }
}
