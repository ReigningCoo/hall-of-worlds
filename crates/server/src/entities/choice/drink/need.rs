//! How much a mob in a fight wants to drink a potion now: plain numbers, so
//! tests can check them without a level. Hand-written first guesses, a
//! baseline for the brains to come (mob combat abilities plan PRs 8 to 11).

/// It drinks for Health once it has lost this share of it, 0 to 100.
pub(crate) const HEAL_AT: i32 = 50;
/// No enemy next to it: a chance to drink, worth this much more.
pub(crate) const UNPRESSED: i32 = 30;
/// A caster short of the Mana its emergency heal needs.
pub(crate) const MANA: i32 = 60;
/// It drinks only for a need scoring at least this.
pub(crate) const DRINK_AT_LEAST: i32 = 80;

/// A Health potion, having lost `hurt` (0 to 100) of its Health, `pressed`
/// by an enemy next to it: past `HEAL_AT` only, so pressed it drinks only
/// once badly hurt.
pub(crate) fn for_health(hurt: i32, pressed: bool) -> i32 {
    match hurt >= HEAL_AT {
        true => hurt + chance(pressed),
        false => 0,
    }
}

/// A Mana potion, for a caster `short` of the Mana it keeps back for an
/// emergency heal.
pub(crate) fn for_mana(short: bool, pressed: bool) -> i32 {
    match short {
        true => MANA + chance(pressed),
        false => 0,
    }
}

fn chance(pressed: bool) -> i32 {
    match pressed {
        true => 0,
        false => UNPRESSED,
    }
}
