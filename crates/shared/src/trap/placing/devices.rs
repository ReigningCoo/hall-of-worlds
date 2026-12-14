//! Which device a generated trap is, how good, poisoned or not, and an arrow
//! trap's arrows. Shares are first guesses.

use crate::coating::{Coating, WEAPON_HITS};
use crate::herb::Stat;
use crate::item::Quality;
use crate::potion::{Contents, Dose};
use crate::trap::{Device, Fuel};

/// Out of 100: how often a coatable generated trap is poisoned, without and
/// with kobolds about. Poisoned ones are harder to find and disarm
/// (`SetTrap::difficulty`) and more dangerous.
pub(super) const POISON_PERCENT: u64 = 10;
pub(super) const KOBOLD_POISON_PERCENT: u64 = 35;

/// One of `options` by `roll`, more often the greater its weight.
pub(super) fn weighted<T: Copy>(roll: u64, options: &[(T, u64)]) -> T {
    let total: u64 = options.iter().map(|&(_, weight)| weight).sum();
    let mut left = roll % total.max(1);
    for &(option, weight) in options {
        if left < weight {
            return option;
        }
        left -= weight;
    }
    options[0].0
}

/// A ground trap's device: natural ground (caves, crypts, ruins) more snares,
/// pits and deadfalls; built floors arrow traps (when a wall is beside it),
/// trapdoors (when a level is below) and spikes; pits only in natural ground
/// or where nothing is below.
pub(super) fn ground_device(roll: u64, natural: bool, has_below: bool, wall: bool) -> Device {
    let pits = natural || !has_below;
    let options: Vec<(Device, u64)> = if natural {
        vec![
            (Device::Snare, 25),
            (Device::Pit { spikes: false }, if pits { 10 } else { 0 }),
            (Device::Pit { spikes: true }, if pits { 5 } else { 0 }),
            (Device::Spikes, 15),
            (Device::Alarm, 15),
            (Device::Net, 10),
            (Device::Deadfall, 10),
            (Device::Gas, 5),
            (Device::Flaming(Fuel::Pitch), 5),
        ]
    } else {
        vec![
            (Device::Spikes, 20),
            (Device::ArrowTrap, if wall { 20 } else { 0 }),
            (Device::Alarm, 15),
            (Device::Trapdoor, if has_below { 10 } else { 0 }),
            (Device::Pit { spikes: true }, if pits { 5 } else { 0 }),
            (Device::Net, 10),
            (Device::Deadfall, 5),
            (Device::Flaming(Fuel::Oil), 10),
            (Device::Snare, 10),
            (Device::Gas, 5),
        ]
    };
    weighted(roll, &options)
}

/// A generated trap's quality: mostly Common, kobolds' a step better more
/// often.
pub(super) fn quality(roll: u64, makers: bool) -> Quality {
    let options = if makers {
        [
            (Quality::Poor, 5),
            (Quality::Common, 45),
            (Quality::Uncommon, 35),
            (Quality::Rare, 15),
        ]
    } else {
        [
            (Quality::Poor, 20),
            (Quality::Common, 55),
            (Quality::Uncommon, 20),
            (Quality::Rare, 5),
        ]
    };
    weighted(roll, &options)
}

/// A poison on a coatable device (`Device::coatable`) some of the time: a
/// paste's harmful doses draining Health, sometimes Strength or Agility too.
pub(super) fn poison(device: Device, roll: u64, makers: bool) -> Option<Coating> {
    let percent = if makers {
        KOBOLD_POISON_PERCENT
    } else {
        POISON_PERCENT
    };
    if !device.coatable() || roll % 100 >= percent {
        return None;
    }
    let roll = roll / 100;
    let mut doses = vec![Dose {
        stat: Stat::Health,
        step: -(2 + (roll % 4) as i16),
    }];
    let weakens = [None, Some(Stat::Strength), Some(Stat::Agility)][((roll / 4) % 3) as usize];
    doses.extend(weakens.map(|stat| Dose { stat, step: -2 }));
    Some(Coating {
        contents: Contents::new(doses),
        quality: quality(roll / 12, makers),
        hits: WEAPON_HITS,
    })
}

/// An arrow trap's arrows: 6 to 12.
pub(super) fn arrows(roll: u64) -> u8 {
    6 + (roll % 7) as u8
}
