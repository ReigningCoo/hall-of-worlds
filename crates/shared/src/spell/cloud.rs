//! Clouds spells leave over cells (magic plan PR 11, fog plan PR 4): steam
//! (Fire + Water), the thickest fog, blocking sight for a few seconds and
//! scalding where it lands; and Fog (Water + Air), harmless, thinner but
//! lasting much longer, thinning sight and muffling sound for sneaking. The
//! server keeps them per cell (`Level::set_spell_fog`), the thicker winning
//! where two meet. Numbers are first guesses.

use serde::{Deserialize, Serialize};

use crate::fog::{FogDensity, STEAM};

/// Seconds a cloud of steam lasts, each.
pub const STEAM_SECONDS: u64 = 5;
/// Seconds a Fog lasts, each.
pub const FOG_SECONDS: u64 = 20;
/// One Fog's density: two cells of it hide what is behind (`fog::OPAQUE`).
pub const FOG_DENSITY: FogDensity = 128;
/// What each Fog after the first adds to its density.
pub const FOG_DENSITY_EACH: FogDensity = 32;
/// The thickest a Fog gets, still thinner than steam.
pub const FOG_DENSITY_MOST: FogDensity = 224;

/// Which cloud a spell leaves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Cloud {
    /// Scalding steam: `fog::STEAM`, `STEAM_SECONDS` a count.
    Steam,
    /// Fog: `FOG_DENSITY`, thicker by `FOG_DENSITY_EACH` a count up to
    /// `FOG_DENSITY_MOST`, `FOG_SECONDS` a count.
    Fog,
}

impl Cloud {
    /// Its key, as in language files.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Fog => "fog",
        }
    }

    /// Seconds it lasts, each of its count.
    pub const fn seconds(self) -> u64 {
        match self {
            Self::Steam => STEAM_SECONDS,
            Self::Fog => FOG_SECONDS,
        }
    }

    /// How thick `count` of it are.
    pub fn density(self, count: u32) -> FogDensity {
        match self {
            Self::Steam => STEAM,
            Self::Fog => {
                let more = u32::from(FOG_DENSITY_EACH) * count.saturating_sub(1);
                let density = (u32::from(FOG_DENSITY) + more).min(u32::from(FOG_DENSITY_MOST));
                density as FogDensity
            }
        }
    }
}
