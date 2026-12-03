//! What may be asked of a pair of footwear besides its material and dye
//! (leatherwork plan PR 4: the leatherwork tools' options): its build,
//! height, toe, heel, fastening and decoration (`roll_to`).

use super::{Build, Decoration, Fastening, Heel, Height, Toe};

/// The options asked for; `None` rolls as usual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FootwearAsk {
    pub build: Option<Build>,
    pub height: Option<Height>,
    pub toe: Option<Toe>,
    pub heel: Option<Heel>,
    pub fastening: Option<Fastening>,
    pub decoration: Option<Decoration>,
}

/// One of `FootwearAsk`'s options: the one a roll couldn't keep to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootwearOption {
    Build,
    Height,
    Toe,
    Heel,
    Fastening,
    Decoration,
}

impl FootwearAsk {
    pub const NONE: Self = Self {
        build: None,
        height: None,
        toe: None,
        heel: None,
        fastening: None,
        decoration: None,
    };
}
