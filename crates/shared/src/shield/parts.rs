//! What a shield is made up of besides its face: `Facing`, `Rim`, `Boss`,
//! `Grip`, `Profile` and `Extras`, each with what it adds to its weight.

use serde::{Deserialize, Serialize};

use crate::material::Material;

/// What covers the face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Facing {
    None,
    Rawhide,
    Leather,
    /// Linen or canvas.
    Canvas,
    Parchment,
    /// Canvas under gesso and paint (pavises).
    Gesso,
    /// A thin bronze skin (aspis).
    Bronze,
    Feathers,
}

impl Facing {
    /// What it adds a square metre, in grams.
    pub const fn grams_per_m2(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Rawhide => 2400,
            Self::Leather => 1800,
            Self::Canvas => 500,
            Self::Parchment => 300,
            Self::Gesso => 3000,
            Self::Bronze => 4400,
            Self::Feathers => 300,
        }
    }

    /// Its material, if it has one.
    pub const fn material(self) -> Option<Material> {
        Some(match self {
            Self::None => return None,
            Self::Rawhide => Material::Rawhide,
            Self::Leather => Material::Leather,
            Self::Canvas | Self::Gesso => Material::Linen,
            Self::Parchment => Material::Parchment,
            Self::Bronze => Material::Bronze,
            Self::Feathers => Material::Feathers,
        })
    }
}

/// What binds the edge, stopping it splitting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rim {
    None,
    /// Stitched rawhide, shrunk on as it dries.
    Rawhide,
    Leather,
    Iron,
    /// Bronze folded over the edge.
    Bronze,
    /// Rattan binding.
    Rattan,
}

impl Rim {
    /// What it adds a metre of edge, in grams.
    pub const fn grams_per_m(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Rawhide | Self::Rattan => 150,
            Self::Leather => 120,
            Self::Bronze => 300,
            Self::Iron => 400,
        }
    }
}

/// A bowl over the hand in the middle of the face (the umbo).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Boss {
    None,
    Domed,
    Conical,
    /// Ending in a spike (adds stab to a bash later).
    Spiked,
    /// Long, down the face (the Republican scutum).
    Spindle,
    /// A ridge down the middle (thyreos).
    Spine,
}

impl Boss {
    /// What it weighs on a face 60 cm or more across, in grams: about a
    /// Viking iron boss's 650. Smaller faces have smaller bosses.
    pub const fn grams(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Domed => 600,
            Self::Conical => 650,
            Self::Spiked => 700,
            Self::Spindle => 900,
            Self::Spine => 400,
        }
    }
}

/// How it is held. Only shown: every shield is held in the hand (owner,
/// 2026-12-01), however it was held in history.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Grip {
    /// A bar behind the boss, held in the fist.
    Fist,
    /// A single handle, with no boss over it.
    Handle,
    /// Straps for the forearm and the hand.
    Enarmes,
    /// A band for the forearm at the centre and a handle at the rim (aspis).
    Argive,
    /// A handle on a staff down the back (isihlangu, salawaku).
    Staff,
}

impl Grip {
    /// What it weighs, in grams.
    pub const fn grams(self) -> u32 {
        match self {
            Self::Handle => 150,
            Self::Fist => 200,
            Self::Enarmes => 250,
            Self::Argive => 400,
            Self::Staff => 400,
        }
    }
}

/// How the face stands out from the flat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Profile {
    Flat,
    /// Convex, like a bowl (aspis, targe).
    Dished,
    /// Curved round the bearer (scutum).
    Curved,
    /// A ridge down the middle (pavise, kanta).
    Ridged,
    /// Its edge rolled back (dhal).
    RolledEdge,
}

/// The extras a shield may have, as a set: spikes, a point on the lower
/// edge, prongs, a lantern, horns' tips, a staff down the back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Extras(u8);

/// One extra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Extra {
    /// Spikes on the face (the lantern shield's, a targe's).
    Spike,
    /// A point on the lower edge (Hungarian shields).
    Point,
    /// Prongs or hooks top and bottom (kalasag, hook shield).
    Prongs,
    /// A lantern to blind with.
    Lantern,
    /// Steel tips on horns (madu).
    Horns,
    /// A staff down the back, its foot sharpened (isihlangu).
    Staff,
}

impl Extra {
    pub const ALL: [Self; 6] = [
        Self::Spike,
        Self::Point,
        Self::Prongs,
        Self::Lantern,
        Self::Horns,
        Self::Staff,
    ];

    /// What it adds, in grams.
    pub const fn grams(self) -> u32 {
        match self {
            Self::Spike | Self::Point => 150,
            Self::Prongs => 400,
            Self::Lantern => 300,
            Self::Horns => 100,
            Self::Staff => 400,
        }
    }

    const fn bit(self) -> u8 {
        1 << self as u8
    }
}

impl Extras {
    pub const NONE: Self = Self(0);

    pub const fn with(self, extra: Extra) -> Self {
        Self(self.0 | extra.bit())
    }

    pub const fn has(self, extra: Extra) -> bool {
        self.0 & extra.bit() != 0
    }

    pub fn iter(self) -> impl Iterator<Item = Extra> {
        Extra::ALL.into_iter().filter(move |&extra| self.has(extra))
    }
}
