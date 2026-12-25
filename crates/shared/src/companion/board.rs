//! Hireling boards (companions plan PR 10): who is looking for work at a
//! town's Inn or Tavern on a world-time day, rolled from the town's seed, the
//! building and the day, the same for everyone (as dailies are). The server
//! works them out and tells a client at the door (`protocol::QuestNews::
//! Hirelings`); a client asks to hire one (`protocol::QuestAsk::Hire`).

mod hireling;
mod quality;

use serde::{Deserialize, Serialize};

pub use hireling::{Hireling, SHARES};
pub use quality::{quality_percent, roll_quality, wage_of, with_quality};

use super::Job;
use crate::creature::CreatureKind;
use crate::poi::{ChunkPos, Poi, PoiKind};
use crate::rng::Seed;
use crate::site::BuildingKind;
use crate::story::Household;

/// Game minutes in a world-time day: a board changes once a day.
pub const DAY_MINUTES: u64 = 24 * 60;

/// How many flavour lines `companion.ftl` has (`hireling-line-<n>`).
pub const LINES: u8 = 12;

/// The world-time day of a world's game minute.
pub fn world_day(minute: u64) -> u64 {
    minute / DAY_MINUTES
}

/// Whether a building of this kind has a hireling board: towns' Inns and
/// Taverns (never The Way Inn, which only keeps them).
pub fn has_board(kind: BuildingKind) -> bool {
    matches!(kind, BuildingKind::Inn | BuildingKind::Tavern)
}

/// How many are on a board: more in larger towns, one fewer at a Tavern than
/// an Inn (Claude's guess).
pub fn board_size(town: PoiKind, building: BuildingKind) -> usize {
    let inn = match town {
        PoiKind::Hamlet => 2,
        PoiKind::Village => 3,
        PoiKind::Town => 4,
        PoiKind::City => 5,
        _ => 2,
    };
    match building {
        BuildingKind::Tavern => inn - 1,
        _ => inn,
    }
}

/// A board as told to a client at the door: who is on it today.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub town: ChunkPos,
    pub building: u16,
    /// The world-time day it is for.
    pub day: u64,
    /// Those not hired yet, in board order.
    pub hirelings: Vec<Hireling>,
}

/// Hiring one from a board, from beside its door: the first day's wage at
/// the share agreed is paid at once from coins carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hire {
    pub town: ChunkPos,
    pub building: u16,
    /// The day of the board they were chosen from (`Board::day`): on another
    /// day someone else has that slot, so it is refused.
    pub day: u64,
    /// Which of the day's board (`Hireling::slot`).
    pub slot: u8,
    /// The share of coins agreed, one of `SHARES`.
    pub share: u8,
}

/// The kinds hirelings may be: the playable peoples.
fn peoples() -> Vec<CreatureKind> {
    (CreatureKind::ALL.into_iter())
        .filter(|kind| kind.def().playable)
        .collect()
}

/// Everyone on `town`'s board at `building` (a building of `kind`) on world
/// day `day`, whether hired or not; none for a building with no board. Each
/// slot's job is rolled first (`Job::roll`), then its people, name, line,
/// quality and body.
pub fn board(town: &Poi, building: u16, kind: BuildingKind, day: u64) -> Vec<Hireling> {
    if !has_board(kind) {
        return Vec::new();
    }
    let peoples = peoples();
    let day = i64::try_from(day).unwrap_or(i64::MAX);
    (0..board_size(town.kind, kind))
        .map(|slot| {
            let at = [i64::from(building), day, slot as i64];
            let own = Seed::new(town.seed.derive("hirelings").at(&at));
            // The job first, from its own seed, so nothing else moves.
            let job = Job::roll(&mut own.derive("job").rng());
            let mut rng = own.derive("kind").rng();
            let creature = peoples[rng.range_u64(0, peoples.len() as u64) as usize];
            let person = Household::new(creature, own.derive("household")).member(0);
            let line = own.derive("line").rng().range_u64(0, u64::from(LINES)) as u8;
            let quality = roll_quality(&mut own.derive("quality").rng());
            let made = (own.derive("body"), quality, line);
            Hireling::new(slot as u8, (creature, job), person, made)
        })
        .collect()
}

#[cfg(test)]
mod tests;
