//! What each outcome does where it lands (magic plan PR 11), beyond Heal:
//! Fire burns, dries the wet and lights fireplaces; reversed, cold burns.
//! Water wets and puts fires out; reversed, ice chills and freezes water to
//! walk on. Steam (fire and water) scalds, puts fires out and leaves a cloud
//! that blocks sight (owner, 2026-11-23); Fog (water and air) leaves a
//! longer, thinner cloud, doing no harm (fog plan PR 4). Heal reversed harms. PR 12: Air
//! knocks back, reversed pulls in; Earth, Poison, Curse, Illusion and Warding
//! leave lasting effects (`lasting`), and reversed (Stoneskin aside) take
//! them away (`ending`). PR 13: Identify finds out what worn things hide,
//! reversed hides it; Mana gives Mana, reversed drains it; Teleport, Light,
//! Haste, Calm, Blessing and Levitate lie on creatures (`utility`), Light
//! lighting the spot when it reaches nobody, and Levitate reversed brings
//! floating things down. Void alone dispels spells' effects a count at a
//! time (`dispel`). Numbers are first guesses.

use crate::dungeon::{Cell, Level};

use super::cloud::Cloud;
use super::combination::{Mixture, Outcome, outcomes};
use super::design::{Spell, Step};
use super::effect::Effect;
use super::ending::Ends;
use super::harm::does_harm;
use super::lasting::{CURSED, ILLUSION, PARALYSED, POISONED, STONESKIN, WARDED};
use super::part::Part;
use super::utility::{
    ANCHORED, BLESSED, CALMED, DARKENED, FRIGHTENED, HASTED, LEVITATING, LIT, SLOWED, TELEPORTING,
    WEAKENED,
};

/// Seconds water stays frozen, each ice.
pub const ICE_SECONDS: u64 = 60;

/// What an outcome does to creatures and to the place it lands on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Acts {
    /// Health lost (`harm::harm_before_resisting`).
    pub harms: bool,
    /// Wets creatures (`condition::wet`).
    pub wets: bool,
    /// Dries the wet.
    pub dries: bool,
    /// Chills creatures (`condition::chill`), if it takes hold.
    pub chills: bool,
    /// Lights fireplaces with kindling in their basket.
    pub lights: bool,
    /// Puts out campfires and fireplaces' and hearths' fires.
    pub douses: bool,
    /// Freezes water round where it lands (`frozen_cells`).
    pub freezes: bool,
    /// Leaves a cloud of steam or fog round where it lands (`cloud_cells`).
    pub clouds: Option<Cloud>,
    /// Knocks creatures away from where the where came from (`Knock::Away`,
    /// Air) or pulls them towards it (`Knock::In`, a vacuum).
    pub knocks: Option<Knock>,
    /// Leaves this lasting effect on creatures (`lasting`, `poison`).
    pub lasts: Option<Part>,
    /// Ends these effects on creatures (`Ends`).
    pub ends: Option<Ends>,
    /// Finds out what is secret about what creatures wear, and secret doors
    /// round where it lands (Identify).
    pub identifies: bool,
    /// Hides it again (Conceal, Identify reversed).
    pub conceals: bool,
    /// Gives Mana (`mana_given`).
    pub gives_mana: bool,
    /// Drains Mana, the caster getting back no more than the spell cost.
    pub drains_mana: bool,
    /// Lights the spots it lands on when it reaches nobody (Light).
    pub glows: bool,
    /// Cuts spells' effects short, a count's time each, the soonest to end
    /// first (Void alone, `dispel`).
    pub dispels: bool,
}

/// Which way Air moves what it lands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knock {
    /// Away from where the where came from.
    Away,
    /// Towards it.
    In,
}

impl Acts {
    /// Whether it does anything to the place itself, not only to creatures:
    /// a first step landing only on such a place doesn't fizzle.
    pub fn on_place(self) -> bool {
        self.lights
            || self.douses
            || self.freezes
            || self.clouds.is_some()
            || self.glows
            || self.identifies
    }
}

/// Whether the spell's first effect step does something to the place it
/// lands on: then a first step that hit nobody still lands on its spots
/// rather than fizzling (Touch → Fire at a fireplace, Missile → Water at a
/// campfire).
pub fn acts_on_place(spell: &Spell) -> bool {
    let first = spell.steps.iter().find_map(|step| match step {
        Step::Effects(effects) => Some(effects),
        Step::Where(_) => None,
    });
    first.is_some_and(|step| outcomes(step).into_iter().any(|(o, _)| acts(o).on_place()))
}

/// What `outcome` does.
pub fn acts(outcome: Outcome) -> Acts {
    let harms = does_harm(outcome);
    let none = Acts::default();
    let part = match outcome {
        Outcome::Mixture(Mixture::Steam) => {
            return Acts {
                harms,
                douses: true,
                clouds: Some(Cloud::Steam),
                ..none
            };
        }
        Outcome::Mixture(Mixture::Fog) => {
            return Acts {
                clouds: Some(Cloud::Fog),
                ..none
            };
        }
        Outcome::Part(part) => part,
    };
    match (part.effect, part.reversed) {
        (Effect::Fire, false) => Acts {
            harms,
            dries: true,
            lights: true,
            ..none
        },
        (Effect::Water, false) => Acts {
            wets: true,
            douses: true,
            ..none
        },
        (Effect::Water, true) => Acts {
            chills: true,
            freezes: true,
            ..none
        },
        (Effect::Air, reversed) => Acts {
            knocks: Some(if reversed { Knock::In } else { Knock::Away }),
            ..none
        },
        (Effect::Identify, reversed) => Acts {
            identifies: !reversed,
            conceals: reversed,
            ..none
        },
        (Effect::Mana, reversed) => Acts {
            gives_mana: !reversed,
            drains_mana: reversed,
            ..none
        },
        (Effect::Light, false) => Acts {
            lasts: Some(LIT),
            ends: Some(Ends::Darkness),
            glows: true,
            ..none
        },
        (Effect::Light, true) => Acts {
            lasts: Some(DARKENED),
            ends: Some(Ends::Light),
            ..none
        },
        (Effect::Levitate, true) => Acts {
            ends: Some(Ends::Levitation),
            ..none
        },
        (Effect::Void, _) => Acts {
            dispels: true,
            ..none
        },
        _ => lasting_or_ending(part, harms),
    }
}

/// What Earth, Poison, Curse, Illusion and Warding do, either way; anything
/// else only harm, if it does.
fn lasting_or_ending(part: Part, harms: bool) -> Acts {
    let none = Acts::default();
    let lasts = |lasting: Part| Acts {
        lasts: Some(lasting),
        ..none
    };
    let ends = |ends: Ends| Acts {
        ends: Some(ends),
        ..none
    };
    match (part.effect, part.reversed) {
        (Effect::Earth, false) => lasts(PARALYSED),
        (Effect::Earth, true) => lasts(STONESKIN),
        (Effect::Poison, false) => lasts(POISONED),
        (Effect::Poison, true) => ends(Ends::Poison),
        (Effect::Curse, false) => lasts(CURSED),
        (Effect::Curse, true) => ends(Ends::Curse),
        (Effect::Illusion, false) => lasts(ILLUSION),
        (Effect::Illusion, true) => ends(Ends::Illusion),
        (Effect::Warding, false) => lasts(WARDED),
        (Effect::Warding, true) => ends(Ends::Spells),
        (Effect::Teleport, false) => lasts(TELEPORTING),
        (Effect::Teleport, true) => lasts(ANCHORED),
        (Effect::Haste, false) => lasts(HASTED),
        (Effect::Haste, true) => lasts(SLOWED),
        (Effect::Calm, false) => lasts(CALMED),
        (Effect::Calm, true) => lasts(FRIGHTENED),
        (Effect::Blessing, false) => lasts(BLESSED),
        (Effect::Blessing, true) => lasts(WEAKENED),
        (Effect::Levitate, false) => lasts(LEVITATING),
        _ => Acts { harms, ..none },
    }
}

/// The cells `count` ices freeze round `(x, y)`: water (murky too) and
/// shallows, never mud, within `count` cells (a square), the middle too; and
/// ice, for what is frozen already to last longer.
pub fn frozen_cells(level: &Level, (x, y): (i64, i64), count: u32) -> Vec<(i64, i64)> {
    round(level, (x, y), count, |cell| {
        cell.is_deep_water() || matches!(cell, Cell::Shallows | Cell::Ice)
    })
}

/// The cells a cloud of `count` steams or fogs covers round `(x, y)`: every cell
/// sight passes through within `count` cells.
pub fn cloud_cells(level: &Level, (x, y): (i64, i64), count: u32) -> Vec<(i64, i64)> {
    round(level, (x, y), count, Cell::is_open)
}

fn round(
    level: &Level,
    (x, y): (i64, i64),
    count: u32,
    wanted: impl Fn(Cell) -> bool,
) -> Vec<(i64, i64)> {
    let reach = i64::from(count.clamp(1, 5));
    let mut cells = Vec::new();
    for cy in y - reach..=y + reach {
        for cx in x - reach..=x + reach {
            if level.contains(cx, cy) && wanted(level.cell(cx, cy)) {
                cells.push((cx, cy));
            }
        }
    }
    cells
}
