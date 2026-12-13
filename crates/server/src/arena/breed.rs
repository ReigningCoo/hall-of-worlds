//! How true a hive's members were to their breed (mob combat abilities plan
//! PR 14), in place of the race's drives (`nature`) for hives: soldiers fight
//! whoever comes near, workers and scouts only in a breed that fights (red),
//! and nobody of a breed that lets passers-by be (black) turns on one who
//! only walks past; and, for that walk past, whether the colony itself
//! turned on them as its breed would.

use shared::behaviour::Caste;

use super::bot::apart;
use super::bout::Bout;
use super::scenario::Layout;
use super::scenario::hives::RED;
use crate::entities::arena_view::{Intention, MobView};

/// A bot this near a member is someone to fight or let be.
const NEAR: i64 = 6;
/// The queen fights only within her chamber, this near.
const QUEEN_NEAR: i64 = 2;

/// The scene's breed (from its first hive group), if it is a hive's.
fn breed_of(bout: &Bout) -> Option<u8> {
    (bout.scenario.mobs.iter()).find_map(|group| group.hive.map(|hive| hive.breed))
}

/// Whether `mob` is fighting.
fn fighting(mob: &MobView) -> bool {
    matches!(
        mob.doing,
        Some(Intention::Charge | Intention::BreakOut | Intention::Cast(_))
    )
}

/// Out of 1000, how often the tested members did as their breed and caste
/// would with a bot near: fought when they should, let be when they should.
pub(super) fn breed_truth(bout: &Bout) -> u32 {
    let Some(breed) = breed_of(bout) else {
        return 500;
    };
    let passing = bout.scenario.layout == Layout::Passing;
    let (mut right, mut seen) = (0u32, 0u32);
    for frame in &bout.frames {
        let bots = frame.bot_cells();
        for mob in frame
            .mobs
            .iter()
            .filter(|mob| bout.tested.contains(&mob.id))
        {
            let Some((caste, _)) = mob.hive else { continue };
            let Some(near) = bots.iter().map(|&at| apart(at, mob.position)).min() else {
                continue;
            };
            let should = match caste {
                Caste::Queen => near <= QUEEN_NEAR,
                _ if near > NEAR => continue,
                _ if passing => breed == RED,
                Caste::Soldier => true,
                Caste::Worker | Caste::Scout => breed == RED,
            };
            if caste == Caste::Queen && near > NEAR {
                continue;
            }
            seen += 1;
            right += u32::from(fighting(mob) == should);
        }
    }
    (right * 1000).checked_div(seen).unwrap_or(500)
}

/// Out of 1000, how a colony met someone walking past: black never turning
/// on them (its goal never Defend), red turning on them with members going
/// at them.
pub(super) fn passed(bout: &Bout) -> u32 {
    let frames = bout.frames.len().max(1) as u32;
    let goal_of = |mobs: &[MobView]| mobs.iter().find_map(|mob| mob.hive.and_then(|h| h.1));
    let defending = (bout.frames.iter())
        .filter(|frame| goal_of(&frame.mobs) == Some("defend"))
        .count() as u32;
    let went = (bout.frames.iter()).any(|frame| frame.mobs.iter().any(fighting));
    match breed_of(bout) {
        Some(RED) => match (defending > 0, went) {
            (true, true) => 1000,
            (true, false) | (false, true) => 500,
            (false, false) => 0,
        },
        _ => 1000 - (defending * 1000 / frames).min(1000),
    }
}
