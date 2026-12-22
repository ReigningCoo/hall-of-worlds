//! A whole Saved Area: what it is drawn as, where it came from, its levels.

use serde::{Deserialize, Serialize};

use super::SavedLevel;
use crate::poi::PoiKind;

/// The format's version, written into every file. Bump it when a change
/// needs old files read differently.
pub const SAVED_AREA_VERSION: u32 = 1;

/// How many cells across a square of wilderness saved is when no size is
/// given (saved areas plan PR 3), and the smallest and largest.
pub const DEFAULT_SQUARE: u16 = 64;
pub const SQUARE_SIZES: std::ops::RangeInclusive<u16> = 16..=256;

fn version() -> u32 {
    SAVED_AREA_VERSION
}

fn is_zero_u8(n: &u8) -> bool {
    *n == 0
}

fn is_zero_u64(n: &u64) -> bool {
    *n == 0
}

/// A static snapshot of a place: a site's levels, or a square of wilderness
/// as one level. Level 0 is the one entered from outside.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedArea {
    /// The format's version it was written with (`SAVED_AREA_VERSION`).
    #[serde(default = "version")]
    pub version: u32,
    /// Its name: the file's stem (letters, digits, `-` and `_`).
    #[serde(default)]
    pub name: String,
    /// The kind of poi it is drawn and treated as (stairs' styles, music,
    /// whether its levels go up or down).
    pub kind: PoiKind,
    /// A note of where it came from, for people ("Castle seed 12, ruin 2").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
    /// The seed hashed looks come from (stairs' styles): the site's own map
    /// seed when captured, so they look as they did.
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub seed: u64,
    /// How ruined it was (0 to 5), for what goes by that.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub ruin: u8,
    /// Whether its last level is a basement, under the ground.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub basement: bool,
    /// When it was captured, in real seconds since 1970, which things lying
    /// about age by (`move_on_to`). None in a hand-written file: its things'
    /// times are taken as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<u64>,
    pub levels: Vec<SavedLevel>,
}

impl SavedArea {
    /// An empty area of `kind` named `name`, to add levels to.
    pub fn new(name: &str, kind: PoiKind) -> Self {
        Self {
            version: SAVED_AREA_VERSION,
            name: name.to_owned(),
            kind,
            source: String::new(),
            seed: 0,
            ruin: 0,
            basement: false,
            saved_at: None,
            levels: Vec::new(),
        }
    }

    /// Whether `name` may name a Saved Area (and its file): 1 to 64 ASCII
    /// letters, digits, `-` and `_`.
    pub fn is_good_name(name: &str) -> bool {
        (1..=64).contains(&name.len())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }
}
