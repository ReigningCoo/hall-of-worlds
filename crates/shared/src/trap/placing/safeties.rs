//! Safeties on the more complicated generated traps, so their denizens can
//! pass them: a lever, hole or heat catch on a wall within reach, a lock
//! whose key one of the level's reachable mobs carries, or the sky (a band of
//! hours). Shares are first guesses.

use super::devices::weighted;
use super::{TrapGround, spots};
use crate::id::Id;
use crate::trap::{Device, Safety, SafetyKind, SetTrap, Sky, TrapPiece};

/// Out of 100: how many traps that can have one get a safety.
pub(super) const SAFETY_PERCENT: u64 = 35;

/// Whether a device is complicated enough to have a safety: not snares,
/// caltrops, spikes or alarms (simple things, walked round by those who know).
pub(super) fn takes_safety(device: Device) -> bool {
    !matches!(
        device,
        Device::Snare | Device::Caltrops | Device::Spikes | Device::Alarm
    )
}

#[derive(Clone, Copy)]
enum Pick {
    Lever,
    Hole,
    Heat,
    Lock,
    Sky,
}

/// Gives `trap` a safety some of the time; a lock's key to hand out, with
/// the number of the mob (from `holders`, all reachable) to carry it.
pub(super) fn add_safety(
    trap: &mut SetTrap,
    ground: &TrapGround,
    holders: &[u32],
    roll: &impl Fn(&[i64]) -> u64,
    new_id: &mut impl FnMut() -> Id,
) -> Option<(Id, u32)> {
    let TrapPiece::Device(device) = trap.piece else {
        return None;
    };
    let (x, y) = trap.at.cell();
    let (x, y) = (i64::from(x), i64::from(y));
    let pick = roll(&[x, y, 40]);
    if !takes_safety(device) || pick % 100 >= SAFETY_PERCENT {
        return None;
    }
    let pick = pick / 100;
    let kind = weighted(
        pick,
        &[
            (Pick::Lever, 35),
            (Pick::Hole, 20),
            (Pick::Heat, 15),
            (Pick::Lock, if holders.is_empty() { 0 } else { 15 }),
            (Pick::Sky, 15),
        ],
    );
    let here = (x as i32, y as i32);
    let wall = spots::wall_near(ground, (x, y), pick / 100);
    let on_wall = |kind| wall.map(|(wx, wy)| Safety::new(kind, (wx as i32, wy as i32)));
    let sky = || {
        let from = ((pick / 10_000) % 24) as u8;
        let to = (from + 4 + ((pick / 240_000) % 5) as u8) % 24;
        Safety::new(SafetyKind::Sky(Sky::Hours { from, to }), here)
    };
    let mut key = None;
    let safety = match kind {
        Pick::Lever => on_wall(SafetyKind::Lever),
        Pick::Hole => on_wall(SafetyKind::Hole),
        Pick::Heat => on_wall(SafetyKind::HeatCatch),
        Pick::Lock => {
            let lock = new_id();
            let holder = holders[((pick / 10_000) % holders.len() as u64) as usize];
            key = Some((lock, holder));
            Some(Safety::new(SafetyKind::Lock(lock), here))
        }
        Pick::Sky => None,
    };
    trap.safety = Some(safety.unwrap_or_else(sky));
    key
}
