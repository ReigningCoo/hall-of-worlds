//! Which of a target's places a blow can land on: high or low enough for the
//! attacker's shoulder, arm and weapon (and the ground between them), near
//! enough at the edge of its reach, and facing it. Some only by stretching:
//! bending low, or lunging.

use super::part::HitPart;
use super::sector::Sector;
use super::striker::Striker;
use crate::combat::{Body, MM_PER_UNIT, Weapon, distance, reach_between};
use crate::facing::Heading;

/// How much higher a lunge reaches, in millimetres. First guess.
pub const LUNGE_MM: i32 = 150;
/// How much further a lunge reaches, in units (`spot`). First guess.
pub const LUNGE_UNITS: u64 = 20;
/// Within this of the end of its reach (units), a blow lands only on the parts
/// sticking out towards the attacker (`PartKind::leads`). First guess.
pub const EDGE_UNITS: u64 = 40;

/// One attacker against one target, as far as where its blow can land goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approach {
    pub striker: Striker,
    /// The weapon's length (0 for bare hands).
    pub weapon_mm: i32,
    /// How much higher the target's ground is than the attacker's, in mm.
    pub rise: i32,
    /// Between their middles, and the furthest a blow reaches (`combat`), in
    /// units.
    pub distance: u64,
    pub reach: u64,
    pub sector: Sector,
}

impl Approach {
    /// `attacker` with `weapon` against `target`, which faces `heading`.
    pub fn new(
        striker: Striker,
        attacker: &Body,
        weapon: &Weapon,
        target: &Body,
        heading: Heading,
    ) -> Approach {
        Approach {
            striker,
            weapon_mm: weapon.length_mm as i32,
            rise: (target.height - attacker.height) * MM_PER_UNIT as i32,
            distance: distance(attacker, target),
            reach: reach_between(attacker.size, weapon.reach(), target.size),
            sector: Sector::of(heading, target.at, attacker.at),
        }
    }
}

/// A place a blow can land on, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reached {
    pub part: HitPart,
    /// Only by bending below the hips or lunging further or higher.
    pub lunge: bool,
    /// Within the attacker's natural zone: its middle between a little under
    /// the attacker's hips and a little over its head, without lunging. Outside it, a blow leaves the attacker out of
    /// position (plan PR 5).
    pub natural: bool,
}

/// The places among `parts` (a target's, `hit_parts`) a blow can land on.
pub fn reachable(parts: &[HitPart], approach: &Approach) -> Vec<Reached> {
    let striker = &approach.striker;
    let long = striker.arm + approach.weapon_mm;
    let slack = approach.reach as i64 - approach.distance as i64;
    let plain = (striker.shoulder - long, striker.shoulder + long);
    let stretched = (striker.hip - long, plain.1 + LUNGE_MM);
    parts
        .iter()
        .filter(|part| approach.sector.sees(part))
        .filter_map(|part| {
            let (low, high) = (part.low + approach.rise, part.high + approach.rise);
            let meets = |(bottom, top): (i32, i32)| high >= bottom && low <= top;
            let need = if part.kind.leads() {
                0
            } else {
                EDGE_UNITS as i64
            };
            let lunge = if meets(plain) && slack >= need {
                false
            } else if meets(stretched) && slack + LUNGE_UNITS as i64 >= need {
                true
            } else {
                return None;
            };
            // Its middle between a little under the hips (hands hanging at the
            // sides are fair, thighs not) and a little over the head.
            let middle = (low + high) / 2;
            let zone = (
                striker.hip - striker.arm / 4,
                striker.crown + striker.arm / 2,
            );
            let natural = !lunge && middle >= zone.0 && middle <= zone.1;
            Some(Reached {
                part: *part,
                lunge,
                natural,
            })
        })
        .collect()
}

/// Each reached place's share of blows landing by size alone, per mille.
pub fn size_shares(reached: &[Reached]) -> Vec<u32> {
    let total: u64 = reached.iter().map(|r| u64::from(r.part.size)).sum();
    reached
        .iter()
        .map(|r| (u64::from(r.part.size) * 1000 / total.max(1)) as u32)
        .collect()
}
