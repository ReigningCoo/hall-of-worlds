//! Wear when two things meet (durability plan PR 3, owner): the wear on one is
//! `base × (H_other / H_mine) × (100 / H_mine) × (100 / T_mine)`, so the softer
//! side wears more and two hard things both wear less (the owner's table:
//! adamantine on adamantine ½×, an adamantine sword on steel armour ¼× and the
//! armour 2×). Amounts in hundredths of a percent; first guesses, to balance by
//! playing.

use super::{SOFT, WearRule};

/// What a blow that lands wears its weapon by, steel on steel at Common:
/// 0.1%, so about a thousand blows on plate before it is blunt and broken,
/// ten times as many on flesh.
pub const BLOW_WEAR: u32 = 10;

/// What armour wears by for each Health it takes off a blow, steel on steel
/// at Common: 0.2% a Health (leather, softer, about 11 times as much).
pub const ARMOUR_WEAR_PER_HEALTH: u32 = 20;

/// What a shield wears by for each Health it keeps off, steel on steel at
/// Common, before how the blow meets how it is made (`shield_wear.rs`): 0.1%
/// a Health (wood, softer, about 16 times as much).
pub const SHIELD_WEAR_PER_HEALTH: u32 = 10;

/// `base` wear on something worn as `mine` meeting something as hard as
/// `other` (steel 100): `base × other × 100 × 100 / (H_mine² × T_mine)`, in
/// hundredths of a percent, at most a whole condition.
pub fn met_wear(base: u64, other: u16, mine: WearRule) -> u16 {
    let hardness = u64::from(mine.hardness.max(1));
    let below = hardness * hardness * u64::from(mine.toughness.max(1));
    let wear = base * u64::from(other) * 100 * 100 / below;
    wear.min(u64::from(super::FULL)) as u16
}

/// A weapon's wear for a blow that met `hardest` (the hardest armour or
/// shield it met, `SOFT` for flesh).
pub fn blow_wear(weapon: WearRule, hardest: u16) -> u16 {
    met_wear(u64::from(BLOW_WEAR), hardest.max(SOFT), weapon)
}

/// A piece of armour's wear for taking `taken` thousandths of Health off a
/// blow by something as hard as `by`, times `head` per mille (blunt heads that
/// bite into armour: `combat::WeaponWear::armour`).
pub fn armour_wear(armour: WearRule, taken: u64, by: u16, head: u16) -> u16 {
    let base = taken * u64::from(ARMOUR_WEAR_PER_HEALTH) / 1000 * u64::from(head) / 1000;
    met_wear(base, by.max(SOFT), armour)
}
