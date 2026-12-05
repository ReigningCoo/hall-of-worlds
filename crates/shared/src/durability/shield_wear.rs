//! A shield's wear for what it keeps off (durability plan PR 3, owner): the
//! harm blocked, by how the blow meets how it is made. Cuts split planks along
//! the grain, stabs pierce, blunt dents and cracks; rattan and hide don't
//! split; a rim slows it. First guesses.

use super::wear::{SHIELD_WEAR_PER_HEALTH, met_wear};
use super::{SOFT, WearRule};
use crate::combat::DamageType;
use crate::shield::{Construction, Rim, ShieldForm};

/// How a damage type wears a construction, per mille of the usual.
pub fn construction_wear(construction: Construction, kind: DamageType) -> u64 {
    use Construction as C;
    let (cut, stab, blunt) = match construction {
        C::Planks => (1500, 1200, 1000),
        C::Laminated => (1000, 1100, 900),
        C::Carved => (1300, 1100, 1000),
        C::Wicker => (1200, 1300, 800),
        C::Rattan => (700, 1200, 700),
        C::Rawhide => (800, 1300, 700),
        C::LayeredHide => (700, 1000, 700),
        C::LeatherOverWood => (900, 1100, 900),
        C::MetalOverWood => (800, 1000, 1100),
        C::Metal => (600, 800, 1200),
        C::Sheet => (800, 1200, 1400),
    };
    match kind {
        DamageType::Cut => cut,
        DamageType::Stab => stab,
        DamageType::Blunt => blunt,
    }
}

/// What a rim leaves of the wear, per mille: a metal one most.
pub fn rim_wear(rim: Rim) -> u64 {
    match rim {
        Rim::None => 1000,
        Rim::Rawhide | Rim::Leather | Rim::Rattan => 850,
        Rim::Iron | Rim::Bronze => 750,
    }
}

/// A shield's wear for keeping `blocked` thousandths of Health of `kind` off,
/// struck by something as hard as `by`.
pub fn shield_wear(
    shield: WearRule,
    form: &ShieldForm,
    (blocked, kind): (u64, DamageType),
    by: u16,
) -> u16 {
    let base = blocked * u64::from(SHIELD_WEAR_PER_HEALTH) / 1000;
    let base = base * construction_wear(form.construction, kind) / 1000;
    let base = base * rim_wear(form.rim) / 1000;
    met_wear(base, by.max(SOFT), shield)
}
