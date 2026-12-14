//! Traps on doors and chests, set off on opening or unlocking them: a
//! needle, gas, an alarm or an arrow trap. Closed doors only (never a gate's
//! leaves or a secret door), and chests (not wardrobes) that can be reached.

use super::TrapGround;
use super::devices::weighted;
use crate::door::gate_partner;
use crate::dungeon::Cell;
use crate::furniture::Furniture;
use crate::trap::{Device, TrapAt};

/// Out of 100: how many closed doors and chests are trapped, without and
/// with kobolds about (first guesses).
pub(super) const DOOR_PERCENT: u64 = 6;
pub(super) const KOBOLD_DOOR_PERCENT: u64 = 15;
pub(super) const CHEST_PERCENT: u64 = 15;
pub(super) const KOBOLD_CHEST_PERCENT: u64 = 35;

/// What a door or chest is trapped with.
fn opened_device(roll: u64) -> Device {
    weighted(
        roll,
        &[
            (Device::Needle, 35),
            (Device::Alarm, 25),
            (Device::Gas, 20),
            (Device::ArrowTrap, 20),
        ],
    )
}

/// The doors trapped, each with its device.
pub(super) fn door_traps(
    ground: &TrapGround,
    makers: bool,
    roll: &impl Fn(&[i64]) -> u64,
) -> Vec<(TrapAt, Device)> {
    let level = ground.level;
    let percent = if makers {
        KOBOLD_DOOR_PERCENT
    } else {
        DOOR_PERCENT
    };
    let mut doors: Vec<(i64, i64)> = level
        .swings()
        .filter(|&(_, swing)| swing.is_shut())
        .map(|(at, _)| at)
        .filter(|&(x, y)| level.cell(x, y) == Cell::Door && gate_partner(level, x, y).is_none())
        .collect();
    doors.sort_unstable();
    doors
        .into_iter()
        .filter(|&(x, y)| roll(&[x, y, 20]) % 100 < percent)
        .map(|(x, y)| {
            let at = TrapAt::Door {
                x: x as i32,
                y: y as i32,
            };
            (at, opened_device(roll(&[x, y, 21])))
        })
        .collect()
}

/// The chests trapped, each with its device.
pub(super) fn chest_traps(
    ground: &TrapGround,
    makers: bool,
    roll: &impl Fn(&[i64]) -> u64,
) -> Vec<(TrapAt, Device)> {
    let percent = if makers {
        KOBOLD_CHEST_PERCENT
    } else {
        CHEST_PERCENT
    };
    let mut chests: Vec<(i64, i64)> = (ground.level.furniture())
        .filter(|piece| matches!(piece.furniture, Furniture::Chest { .. }))
        .map(|piece| piece.at)
        .collect();
    chests.sort_unstable();
    chests
        .into_iter()
        .filter(|&(x, y)| roll(&[x, y, 22]) % 100 < percent)
        .map(|(x, y)| {
            let at = TrapAt::Chest {
                x: x as i32,
                y: y as i32,
            };
            (at, opened_device(roll(&[x, y, 23])))
        })
        .collect()
}
