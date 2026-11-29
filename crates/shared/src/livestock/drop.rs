//! How hard organs are to take, and how rare the stones are (owner,
//! 2026-11-28, replacing decision 9's drop chances: every organ is there,
//! the rarer ones harder to take whole; only the stones are rolled).

/// Chances are out of this: hundredths of a percent.
pub const OUT_OF: u32 = 10_000;

/// The Butchery percent needed to take an organ with this base percent (the
/// research's drop chance) whole: the lower its base, the smaller and more
/// delicate it is, so the harder. 70% of what the base falls short of 100:
/// liver (70) 21, brain (30) 49, thyroid (20) 56. A stone (gallstone, bezoar,
/// os cordis) asks most of all, 60 more than its base would.
pub fn organ_requirement(base: u8, stone: bool) -> u8 {
    let short = u32::from(100 - base.min(100));
    let asked = short * 7 / 10 + if stone { 60 } else { 0 };
    asked.min(100) as u8
}

/// The chance, out of `OUT_OF`, that an animal has a stone with this base
/// percent: the base itself (an ox bezoar 1%), rolled once at its death.
pub fn stone_chance(base: u8) -> u32 {
    u32::from(base.min(100)) * 100
}
