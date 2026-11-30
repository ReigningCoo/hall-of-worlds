//! How long a shot or throw takes (ranged weapons plan PR 4): drawing (a bow
//! by its draw against Strength, a sling's whirl, a throw's swing by weight),
//! aiming (shorter by skill), loosing, then reloading (`reload_ms`, PR 2).
//! In milliseconds, turned into energy (`shared::energy`) at normal speed, so
//! a quicker creature shoots sooner as it does everything sooner. First
//! guesses, to tune by playing.

use super::{AmmoFrom, Family, HeldLauncher, reload_ms};
use crate::energy::{ACTION_TICKS_PER_SECOND, NORMAL_SPEED};
use crate::item::ItemKind;

/// Aiming at no skill, and the most skill takes off it (at 100%).
pub const AIM_MS: u32 = 1200;
pub const AIM_SKILL_SAVING_MS: u32 = 800;
/// After loosing, a moment before anything else.
pub const LOOSE_MS: u32 = 250;
/// A bow drawn at just its Strength: half of it fixed, half by how much
/// heavier it is than its archer can draw easily (at most three times).
const BOW_DRAW_MS: u32 = 1200;
/// A throw: a swing, and more the heavier, at most `THROW_MOST_MS`.
const THROW_MS: u32 = 500;
const THROW_MOST_MS: u32 = 2000;

/// The parts of one shot, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShotTiming {
    /// Drawing the bow, whirling the sling, swinging the arm.
    pub draw: u32,
    pub aim: u32,
    /// Spanning and fetching the next shot (none for a throw).
    pub reload: u32,
}

impl ShotTiming {
    /// How long until it looses: drawing and aiming, a wind-up as an attack's.
    pub fn wind_up_ms(&self) -> u32 {
        self.draw.saturating_add(self.aim)
    }

    /// The whole shot: the wind-up, loosing, and reloading for the next.
    pub fn total_ms(&self) -> u32 {
        (self.wind_up_ms())
            .saturating_add(LOOSE_MS)
            .saturating_add(self.reload)
    }

    /// The wind-up in energy.
    pub fn wind_up(&self) -> u32 {
        ms_energy(self.wind_up_ms())
    }

    /// The whole shot in energy, as an action's cost.
    pub fn cost(&self) -> u32 {
        ms_energy(self.total_ms())
    }
}

/// Energy taking `ms` at normal speed (`energy::NORMAL_SPEED` a tick).
pub fn ms_energy(ms: u32) -> u32 {
    let per_second = u64::from(NORMAL_SPEED) * ACTION_TICKS_PER_SECOND as u64;
    (u64::from(ms) * per_second / 1000).min(u64::from(u32::MAX)) as u32
}

/// Aiming, by the weapon's skill as a percentage (`combat::skill_percent`).
pub fn aim_ms(skill: u64) -> u32 {
    AIM_MS - AIM_SKILL_SAVING_MS * skill.min(100) as u32 / 100
}

/// Drawing `held` with `strength`: a bow by how hard it is to draw for them,
/// a crossbow nothing (spanned while reloading), a sling's whirl, a breath,
/// a throw by the weight thrown (`grams`).
pub fn draw_ms(held: &HeldLauncher, strength: u16) -> u32 {
    let size = held.item.made.size;
    match held.family() {
        Family::Bow => {
            let asked = held.ranged().and_then(|form| form.strength_asked(size));
            let asked = u32::from(asked.unwrap_or(0));
            let hard = (asked * 1000 / u32::from(strength.max(1))).min(3000);
            BOW_DRAW_MS / 2 + BOW_DRAW_MS / 2 * hard / 1000
        }
        Family::Crossbow => 0,
        Family::Sling => 1200,
        Family::Blowgun => 400,
        Family::SpearThrower => 900,
        Family::Net => 1500,
        Family::Lasso => 2000,
        Family::Dart | Family::Club | Family::Boomerang | Family::Bolas => {
            (THROW_MS + held.item.total_weight() / 2).min(THROW_MOST_MS)
        }
    }
}

/// One shot with `held` by someone of `strength` and `skill` (a percentage),
/// its next shot coming `from` there (`None` for a throw: nothing to
/// reload) with `tools` tied to the belt.
pub fn shot_timing(
    held: &HeldLauncher,
    strength: u16,
    skill: u64,
    from: Option<AmmoFrom>,
    tools: &[ItemKind],
) -> ShotTiming {
    let reload = match (held.ranged(), from) {
        (Some(form), Some(from)) => reload_ms(form, held.item.made.size, from, tools),
        _ => 0,
    };
    ShotTiming {
        draw: draw_ms(held, strength),
        aim: aim_ms(skill),
        reload,
    }
}
