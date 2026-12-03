//! `Hanger`: which of the three holders it is, with the weapons each takes
//! and the lengths each is made in.

use serde::{Deserialize, Serialize};

use crate::item::ItemKind;

/// A sheath, a scabbard or a frog: one `ItemKind` each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hanger {
    /// A knife's or dagger's.
    Sheath,
    /// A sword's.
    Scabbard,
    /// A loop (or, metal-fitted, a hook) an axe's, mace's or hammer's haft
    /// hangs in by its head.
    Frog,
}

impl Hanger {
    pub const ALL: [Self; 3] = [Self::Sheath, Self::Scabbard, Self::Frog];

    /// Its kind of item.
    pub const fn kind(self) -> ItemKind {
        match self {
            Self::Sheath => ItemKind::Sheath,
            Self::Scabbard => ItemKind::Scabbard,
            Self::Frog => ItemKind::Frog,
        }
    }

    /// The holder this kind of item is, if it is one.
    pub const fn of(kind: ItemKind) -> Option<Self> {
        match kind {
            ItemKind::Sheath => Some(Self::Sheath),
            ItemKind::Scabbard => Some(Self::Scabbard),
            ItemKind::Frog => Some(Self::Frog),
            _ => None,
        }
    }

    /// The one holding this kind of weapon, if any does.
    pub fn for_weapon(kind: ItemKind) -> Option<Self> {
        Self::ALL.into_iter().find(|hanger| hanger.takes_kind(kind))
    }

    /// Whether it takes this kind of weapon at all, before fitting it.
    pub fn takes_kind(self, kind: ItemKind) -> bool {
        self.kind()
            .def()
            .container
            .is_some_and(|inside| inside.takes(kind))
    }

    /// The lengths it is made in, in mm: the longest blade (a frog: haft) it
    /// takes. A sheath's and scabbard's in 5 cm steps over the blades they
    /// take (`blade`'s short, medium and long spans); a frog's in 10 cm steps
    /// over one-handed hafts.
    pub fn lengths(self) -> impl Iterator<Item = u16> {
        let (first, last, step) = match self {
            Self::Sheath => (100, 350, 50),
            Self::Scabbard => (400, 1000, 50),
            Self::Frog => (400, 900, 100),
        };
        (first..=last).step_by(step)
    }

    /// What it is called, after what it is made of.
    pub const fn noun(self) -> &'static str {
        match self {
            Self::Sheath => "Sheath",
            Self::Scabbard => "Scabbard",
            Self::Frog => "Frog",
        }
    }
}
