//! How much a hireling's morale moves (companions plan PR 11), and how it
//! feeds its courage. The figures are Claude's first guesses, to balance.
//! Falls: a missed wage, being left at low Health, being knocked out (more
//! when its owner wasn't fighting, by the harm it took); gifts of coins
//! raise it up to `GIFT_CAP` by their worth against its wage; deeds done
//! together raise it to the top (`Morale::deed`).

use super::{GIFT_CAP, HIRED_MORALE};

/// What a missed day's wage takes off.
pub const MISSED_WAGE: u8 = 20;

/// Health below this, per mille of its most, counts as low.
pub const LOW_HEALTH_PER_MILLE: u16 = 250;

/// Every this many seconds left at low Health (up, with its owner), morale
/// falls by `LOW_HEALTH_FALL`.
pub const LOW_HEALTH_SECONDS: u64 = 30;

/// What each stretch at low Health takes off.
pub const LOW_HEALTH_FALL: u8 = 2;

/// What being knocked out always takes off.
pub const KNOCKED_OUT_FALL: u8 = 5;

/// What a day's wage given as a gift adds.
pub const GIFT_PER_WAGE: u64 = 10;

/// What being knocked out takes off: `KNOCKED_OUT_FALL`, and when its owner
/// wasn't fighting at the time, as much again for every 40 per mille of its
/// most Health it lost in that fight (`harm_per_mille`, at most 1000: up to
/// 25 more).
pub fn knocked_out_fall(harm_per_mille: u32, owner_fighting: bool) -> u8 {
    let more = match owner_fighting {
        true => 0,
        false => harm_per_mille.min(1000) / 40,
    };
    KNOCKED_OUT_FALL.saturating_add(more as u8)
}

/// What a gift of `copper` raises morale by for a hireling paid `wage` a
/// day: `GIFT_PER_WAGE` a day's wage, at least 1 for any coins, never past
/// `GIFT_CAP` (`Morale::gift` keeps to it).
pub fn gift_raise(copper: u64, wage: u32) -> u8 {
    if copper == 0 {
        return 0;
    }
    let raise = copper * GIFT_PER_WAGE / u64::from(wage.max(1));
    raise.clamp(1, u64::from(GIFT_CAP)) as u8
}

/// What gear worth `copper` takes off a hireling paid `wage` a day when taken
/// back from it, knocked out or through trade (companions plan PR 13,
/// companions' home plan PR 3): half as much as giving it raised morale
/// (`gift_raise`; owner), without the gift cap, at least 1 and at most all of
/// it. `Morale::fall_keeping_one` never takes it below 1.
pub fn gear_taken_fall(copper: u64, wage: u32) -> u8 {
    if copper == 0 {
        return 0;
    }
    let fall = copper * GIFT_PER_WAGE / (2 * u64::from(wage.max(1)));
    fall.clamp(1, u64::from(super::MORALE_MOST)) as u8
}

/// Morale a taking through trade may not leave a hireling under: it refuses
/// one that would (companions' home plan PR 3; Claude's guess, to confirm).
pub const TAKING_FLOOR: u8 = 30;

/// How far morale moves back towards a new hireling's (`HIRED_MORALE`) for
/// each day's pay paid while it rests at The Way Inn, kept or waiting
/// (companions' home plan PR 3; Claude's guess).
pub const DRIFT_A_DAY: u8 = 10;

/// A hireling's morale after a trade with its owner: raised by what it is
/// given, worth `given` copper (up to the gift cap, `Morale::gift`), then
/// lowered by what it is asked for, worth `taken` (`gear_taken_fall`).
pub fn after_trade(morale: super::Morale, given: u64, taken: u64, wage: u32) -> super::Morale {
    let mut after = morale;
    after.gift(gift_raise(given, wage));
    after.fall(gear_taken_fall(taken, wage));
    after
}

/// Whether a hireling at `morale` lets its owner take things worth `taken`
/// copper while giving it things worth `given`: nothing taken, or its morale
/// left at `TAKING_FLOOR` or more.
pub fn may_take(morale: super::Morale, given: u64, taken: u64, wage: u32) -> bool {
    taken == 0 || after_trade(morale, given, taken, wage).value() >= TAKING_FLOOR
}

/// A hireling's courage with its morale: its race's drive moved by half of
/// how far morale is from a new hireling's (`HIRED_MORALE`), 0 to 100.
pub fn courage_with(courage: u8, morale: u8) -> u8 {
    let moved = i32::from(courage) + (i32::from(morale) - i32::from(HIRED_MORALE)) / 2;
    moved.clamp(0, 100) as u8
}
