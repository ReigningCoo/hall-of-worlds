//! Entangling (ranged weapons plan PR 7, owner 2026-11-29): bolas trip or
//! slow, throwing nets hold until cut or struggled free, lassos hold while
//! pulled. Each lies on its creature as a timed effect
//! (`bonus::Source::Entangled`): held still (no energy until it ends, as a
//! spell's paralysis) or slowed (`Stat::Speed`). How long a hold lasts is
//! worked out when it takes: by the thrower's Entangling skill and the
//! weapon's quality against the held one's Strength, cut quicker with a
//! cutting blade held. Nets and lassos hold a second at a time (the
//! server's), a lasso while its thrower keeps pulling. Numbers are first
//! guesses.

use serde::{Deserialize, Serialize};

use super::Family;
use crate::bonus::{Bonus, Effect, EndsOn, PER_CENT, Source, Stat};
use crate::combat::{MEDIAN, quality_factor};
use crate::creature::{Location, Size};
use crate::energy::ACTION_TICKS_PER_SECOND;
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;

/// What entangling left on a creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Tangle {
    /// Bolas round the legs: down, held still.
    Tripped,
    /// Bolas round anything else, or after tripping: slower.
    Slowed,
    /// Under a net: held still until struggled or cut free.
    Netted,
    /// Caught by a lasso: held still while pulled.
    Lassoed,
    /// Caught in a snare or jaw trap: held still until struggled free
    /// (traps plan PR 2).
    Snared,
    /// Fallen into a pit: kept in until climbed out (traps plan PR 2).
    InPit,
    /// Wrapped in a constrictor's coils: held still until squeezed free
    /// (Bestiary plan PR 13, `CreatureKind::constricts`).
    Constricted,
}

impl Tangle {
    /// Whether it holds its bearer still (no energy while it lasts).
    pub fn holds(self) -> bool {
        !matches!(self, Self::Slowed)
    }

    /// Its selector in the language files (`effect-tangle`).
    pub fn key(self) -> &'static str {
        match self {
            Self::Tripped => "tripped",
            Self::Slowed => "slowed",
            Self::Netted => "netted",
            Self::Lassoed => "lassoed",
            Self::Snared => "snared",
            Self::InPit => "in-pit",
            Self::Constricted => "constricted",
        }
    }
}

/// What a thrown thing that catches does to whoever it meets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entangler {
    Bolas,
    Net,
    Lasso,
}

impl Entangler {
    /// The entangler `item` is, if it is one.
    pub fn of(item: &Item) -> Option<Self> {
        match &item.form {
            Some(ItemForm::Ranged(form)) => match form.family() {
                Family::Bolas => Some(Self::Bolas),
                Family::Net => Some(Self::Net),
                Family::Lasso => Some(Self::Lasso),
                _ => None,
            },
            _ => None,
        }
    }

    /// Whether it stays on whoever it catches until they are free (a net, a
    /// lasso), rather than falling at their feet (bolas).
    pub fn stays(self) -> bool {
        !matches!(self, Self::Bolas)
    }
}

/// Seconds bolas round the legs hold someone down.
pub const TRIP_SECONDS: u64 = 2;
/// Seconds bolas slow someone, after tripping or instead of it.
pub const SLOW_SECONDS: u64 = 6;
/// How much slower bolas make someone, in percent.
pub const SLOW_PERCENT: i32 = 40;
/// How long a net holds a median creature at no skill, in milliseconds.
pub const NET_MS: u64 = 8_000;
/// How long a lasso holds a median creature at no skill, struggling against
/// the pull, in milliseconds.
pub const LASSO_MS: u64 = 6_000;
/// The shortest and longest any hold lasts, in milliseconds.
pub const HOLD_MS: (u64, u64) = (2_000, 20_000);
/// How a cutting blade held shortens a hold, in percent of it.
pub const CUT_PERCENT: u64 = 50;
/// A net's or lasso's hold is laid on this long at a time, so one let go of
/// early is soon free.
pub const TANGLE_STEP_MS: u64 = 1_000;

/// What bolas do to someone of `size` struck at `location` from `now`:
/// tripped and then slowed round the legs (not anything bigger than Large,
/// which they only slow), slowed anywhere else.
pub fn bolas(location: Option<Location>, size: Size, now: u64) -> Vec<Effect> {
    let legs = matches!(
        location,
        Some(Location::Legs | Location::Feet | Location::Forelegs | Location::Hindlegs)
    );
    let slowed = |seconds: u64| {
        let slow = Bonus::percent(Stat::Speed, -SLOW_PERCENT * PER_CENT);
        tangle(Tangle::Slowed, vec![slow], now, seconds * 1000)
    };
    if legs && size <= Size::Large {
        // Slowed from now, so for as long again once up.
        vec![
            tangle(Tangle::Tripped, Vec::new(), now, TRIP_SECONDS * 1000),
            slowed(TRIP_SECONDS + SLOW_SECONDS),
        ]
    } else {
        vec![slowed(SLOW_SECONDS)]
    }
}

/// How long `entangler` (a net or lasso) of `quality` thrown at `skill` %
/// holds someone of `strength`, in milliseconds: longer by skill (twice at
/// 100%) and quality, shorter by Strength against the median, by
/// `CUT_PERCENT` if they hold a cutting blade; within `HOLD_MS`.
pub fn hold_ms(
    entangler: Entangler,
    quality: Quality,
    skill: u64,
    strength: u16,
    cutting: bool,
) -> u64 {
    let base = match entangler {
        Entangler::Lasso => LASSO_MS,
        _ => NET_MS,
    };
    let ms = base * (100 + skill.min(100)) / 100 * quality_factor(quality) / 1000;
    let ms = ms * MEDIAN / u64::from(strength.max(1));
    let ms = if cutting { ms * CUT_PERCENT / 100 } else { ms };
    ms.clamp(HOLD_MS.0, HOLD_MS.1)
}

/// A hold of `kind` lasting `ms` from `now`.
pub fn hold(kind: Tangle, now: u64, ms: u64) -> Effect {
    tangle(kind, Vec::new(), now, ms)
}

/// Action ticks in `ms`, rounded up.
pub fn ms_ticks(ms: u64) -> u64 {
    (ms * ACTION_TICKS_PER_SECOND as u64).div_ceil(1000)
}

fn tangle(kind: Tangle, bonuses: Vec<Bonus>, start: u64, ms: u64) -> Effect {
    Effect {
        source: Source::Entangled(kind),
        bonuses,
        start,
        end: Some(start + ms_ticks(ms)),
        ends_on: EndsOn::NOTHING,
    }
}
