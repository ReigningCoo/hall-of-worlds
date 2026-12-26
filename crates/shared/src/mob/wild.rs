//! Who lives in the wilderness: a few creatures to each block, by its land
//! (the livestock table's wild forms and feral herds, natives, highland cattle:
//! `wild_shares`), from the secret seed and the block's position alone, so a
//! block let go and made again has them back as they were.

use super::family;
use super::herd::{Age, Herd};
use super::hoard::hoards;
use super::raid::{AMBUSH_MEMBERS, AMBUSH_ROLL, Near, Raid, ambush_den};
use super::roster::Roster;
use super::wild_den::{SPREAD, around, den, starts_on};
use super::wild_looks::wild_looks;
use super::wild_prey::{PREY_MEMBERS, prey_near};
use super::wild_shares::{Around, Form, Resident, shares};
use super::{Spawn, looks, roll_member_coins, roll_member_gear};
use crate::alignment::Alignment;
use crate::behaviour::{Band, Member};
use crate::climate::Biome;
use crate::dungeon::Level;
use crate::gender::Gender;
use crate::id::Id;
use crate::livestock::stages_of;
use crate::rng::Seed;
use crate::sheet::{Attributes, Build};
use crate::wilderness::BlockPos;

#[cfg(test)]
#[path = "wild_arachnid_tests.rs"]
mod arachnid_tests;
#[cfg(test)]
#[path = "wild_dragon_tests.rs"]
mod dragon_tests;
#[cfg(test)]
#[path = "wild_plains_tests.rs"]
mod plains_tests;
#[cfg(test)]
#[path = "wild_serpent_tests.rs"]
mod serpent_tests;
#[cfg(test)]
#[path = "wild_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "wild_vermin_tests.rs"]
mod vermin_tests;
#[cfg(test)]
#[path = "wild_water_tests.rs"]
mod water_tests;

/// Marks these hashes as being for wild mobs.
pub(super) const PURPOSE: i64 = 0x0077_696c;

/// In this many blocks out of 100, nothing lives.
const EMPTY_PERCENT: u64 = 45;

/// In desert blocks, this many out of 100 are empty: little lives there.
const DESERT_EMPTY_PERCENT: u64 = 75;

/// How many herds of kept animals' kinds out of 100 have young with them.
const YOUNG_PERCENT: u64 = 40;

/// Which of a block's rolls is its band's number.
const BAND_ROLL: i64 = 90;

/// How many places are tried for each.
pub(super) const TRIES: i64 = 16;

/// What a wild block's land is like at its middle, for who lives there: its
/// biome, its height above the sea in whole metres (on surfaces that aren't
/// in metres, the height scale's own metres) and its temperature in whole °C.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Habitat {
    pub biome: Biome,
    pub metres: i32,
    pub celsius: i32,
}

impl Habitat {
    /// Low land of a biome at a middling temperature for it, where nothing
    /// more is known (the development area).
    pub fn typical(biome: Biome) -> Self {
        let celsius = match biome {
            Biome::Tundra => -5,
            Biome::BorealForest => 3,
            Biome::Grassland | Biome::Woodland => 10,
            Biome::SeasonalForest | Biome::TemperateRainforest => 14,
            Biome::Desert | Biome::Savanna | Biome::TropicalRainforest => 26,
        };
        Habitat {
            biome,
            metres: 0,
            celsius,
        }
    }
}

/// A block's creatures (`level`: its cells; `land`: what it is like at its
/// middle; `roster`: its planet's, for which natives live there; `near`: what
/// is not far off, such as a bandit camp whose ambush may lie in wait there
/// instead: `raid.rs`): none, or a pack or herd of one kind round a den on open ground,
/// chosen by `wild_shares::shares`. A herd of a kept animal's kind sometimes
/// has young (`YOUNG_PERCENT`), born in one season, their mother first.
/// Each one's number is its own across the wilderness (from a hash), and its
/// id `wild_mob_id`.
pub fn wild_spawns(
    seed: Seed,
    block: BlockPos,
    level: &Level,
    land: Habitat,
    roster: Roster,
    near: Near,
) -> Vec<Spawn> {
    let roll = |what: i64| seed.at(&[PURPOSE, block.x, block.y, what]);
    let here = Block { seed, block, level };
    let around = Around {
        settled: near.settled,
        ..around(level)
    };
    if let Some(raid) = near.raid
        && roll(AMBUSH_ROLL) % 100 < Raid::percent(around.people)
        && let Some(den) = ambush_den(level, &roll)
    {
        let ambush = Raid::resident();
        return here.group(ambush, Some(raid.band()), den, AMBUSH_MEMBERS, &roll);
    }
    let lives_here = shares(land, around, roster);
    let empty = if land.biome == Biome::Desert {
        DESERT_EMPTY_PERCENT
    } else {
        EMPTY_PERCENT
    };
    if lives_here.is_empty() || roll(0) % 100 < empty {
        return Vec::new();
    }
    let resident = pick(roll(1), &lives_here);
    let Some(den) = den(level, resident.kind, resident.place, &roll) else {
        return Vec::new();
    };
    let mut mobs = here.group(resident, None, den, 0, &roll);
    // A pack's prey may live not far off, to be hunted (`wild_prey`).
    if let Some((prey, at)) = prey_near(resident.kind, den, &lives_here, level, &roll) {
        mobs.extend(here.group(prey, None, at, PREY_MEMBERS, &roll));
    }
    mobs
}

/// The block whose creatures are being made.
struct Block<'a> {
    seed: Seed,
    block: BlockPos,
    level: &'a Level,
}

impl Block<'_> {
    /// A pack or herd of `resident` round `den`, one band (`band`, else its
    /// own), its members numbered from `first` among the block's (0 for the
    /// block's own, so its rolls are as they always were).
    fn group(
        &self,
        resident: Resident,
        band: Option<Band>,
        den: (i64, i64),
        first: i64,
        roll: &impl Fn(i64) -> u64,
    ) -> Vec<Spawn> {
        let (seed, block, level) = (self.seed, self.block, self.level);
        let kind = resident.kind;
        // Some leave their young as they hatch (snakes).
        let stages = stages_of(kind).filter(|_| !kind.leaves_young());
        let (fewest, most) = resident.pack;
        let grown = fewest + roll(100 + first) % (most - fewest + 1);
        // One with a hoard shares it with nobody.
        let keeper = hoards(kind);
        let young = if stages.is_some() && !keeper && roll(101 + first) % 100 < YOUNG_PERCENT {
            family::young_with(kind, roll(102 + first))
        } else {
            0
        };
        let herd = Herd { seed, block };
        // The whole pack or herd is one band; a placed one's (bandits) made
        // for its variant.
        let band = band.unwrap_or_else(|| match resident.band {
            Some(key) => Band::placed(Seed::new(roll(BAND_ROLL + first)), key),
            None => Band(roll(BAND_ROLL + first)),
        });
        let mut mobs: Vec<Spawn> = Vec::new();
        for index in 0..(grown + young) as i64 {
            let member = first + index;
            let own = |what: i64| roll(1000 + member * 100 + what);
            let age = match young {
                0 if keeper => Age::Keeper,
                0 => Age::Any,
                _ if index < grown as i64 => Age::Grown,
                _ => Age::Young,
            };
            let band = family::band(kind, band, age, roll(BAND_ROLL + first));
            let banded = Member { kind, band };
            let Some(number) = herd.number(member, age, stages) else {
                continue;
            };
            let spot = (0..TRIES).find_map(|attempt| {
                let span = (2 * SPREAD + 1) as u64;
                let x = den.0 + (own(attempt * 2) % span) as i64 - SPREAD;
                let y = den.1 + (own(attempt * 2 + 1) % span) as i64 - SPREAD;
                let free = mobs.iter().all(|mob| mob.position != (x, y));
                (starts_on(level, kind, x, y) && free).then_some((x, y))
            });
            let Some(position) = spot else {
                continue;
            };
            let gender = match Gender::rolled(own(61)) {
                // A herd with young is led by their mother.
                _ if young > 0 && index == 0 => Gender::Female,
                _ if family::pairs(kind) => family::of_pair(index, own(63)),
                // Nothing gelds wild animals.
                Gender::Neutral if resident.form == Form::Wild => {
                    [Gender::Male, Gender::Female][(own(63) % 2) as usize]
                }
                gender => gender,
            };
            let mut appearance = looks(&own, kind, gender).fitted(kind, gender);
            if resident.form == Form::Wild {
                appearance = wild_looks(kind, gender, appearance);
            }
            mobs.push(Spawn {
                number,
                kind,
                position,
                appearance,
                gender,
                alignment: Alignment::rolled_for(banded, own(62)),
                attributes: Attributes::for_kind(
                    kind,
                    gender,
                    &Build::rolled(&mut Seed::new(own(60)).rng()),
                ),
                gear: roll_member_gear(&own, banded),
                coins: roll_member_coins(&own, banded),
                penned: false,
                void: false,
                boss: None,
                band,
                hive: None,
                size: None,
            });
        }
        mobs
    }
}

/// The resident a roll lands on among the weights.
pub(super) fn pick(rolled: u64, lives_here: &[(Resident, u64)]) -> Resident {
    let total: u64 = lives_here.iter().map(|&(_, share)| share).sum();
    let mut left = rolled % total.max(1);
    lives_here
        .iter()
        .find(|&&(_, share)| {
            let here = left < share;
            left = left.saturating_sub(share);
            here
        })
        .map_or(lives_here[0].0, |&(resident, _)| resident)
}

/// The id of the wild mob with this number: always the same, so nothing needs
/// saving for a mob nobody has done anything to.
pub fn wild_mob_id(seed: Seed, number: u32) -> Id {
    let hash = seed.at(&[PURPOSE, i64::from(number)]);
    let bytes = [hash.to_le_bytes(), u64::from(number).to_le_bytes()].concat();
    Id(uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_OID, &bytes))
}
