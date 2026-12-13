//! What a bout's frames add up to for its tested mobs: how often they fought
//! with someone near, fled when hurt, kept with their kin, changed their
//! minds, held back unhurt, stood stuck, and what came of it. Fitness is
//! worked out from these (`fitness`).

use super::bot::{Style, apart};
use super::bout::Bout;
use super::tally::{Seen, Tally, Track};
use crate::entities::arena_view::MobView;

/// Someone this near counts as near enough to fight or flee from.
pub(super) const NEAR: i64 = 10;

/// Adds up `bout` for its tested mobs.
pub(super) fn measure(bout: &Bout) -> Tally {
    let mut tally = Tally {
        tested: bout.tested.len() as u32,
        seconds: bout.frames.len() as f32 / 20.0,
        ..Tally::default()
    };
    let mut tracks: Vec<Track> = bout.tested.iter().map(|_| Track::default()).collect();
    let first_others = others_alive(bout, 0);
    let fighters: Vec<usize> = (bout.scenario.bots.iter().enumerate())
        .filter(|(_, style)| **style != Style::Watcher)
        .map(|(n, _)| n)
        .collect();
    let mut lowest = vec![1000u16; fighters.len()];
    for frame in &bout.frames {
        for (slot, &n) in fighters.iter().enumerate() {
            let bot = &frame.bots[n];
            let health = if bot.on.is_some() { bot.health } else { 0 };
            lowest[slot] = lowest[slot].min(health);
        }
        let bots = frame.bot_cells();
        let bot_health: u32 = frame.bots.iter().map(|bot| u32::from(bot.health)).sum();
        for (track, &id) in tracks.iter_mut().zip(&bout.tested) {
            let Some(mob) = frame.mob(id) else { continue };
            let nearest = nearest_other(mob, &frame.mobs, &bots);
            let kin = nearest_kin(mob, &frame.mobs);
            let seen = Seen {
                tick: frame.tick,
                near: nearest.is_some_and(|d| d <= NEAR),
                kin,
                bot_health,
            };
            tally.see(track, mob, seen);
        }
    }
    tally.alive = (bout.tested.iter())
        .filter(|&&id| {
            bout.frames
                .last()
                .is_some_and(|frame| frame.mob(id).is_some())
        })
        .count() as u32;
    tally.others_killed = first_others.saturating_sub(others_alive(bout, bout.frames.len() - 1));
    tally.bot_harm = match fighters.len() {
        0 => 0,
        count => lowest.iter().map(|&low| 1000 - u32::from(low)).sum::<u32>() / count as u32,
    };
    tally
}

/// How far the nearest bot, or mob of another kind, is from `mob`.
fn nearest_other(mob: &MobView, mobs: &[MobView], bots: &[(i64, i64)]) -> Option<i64> {
    let other_mobs = (mobs.iter())
        .filter(|other| other.kind != mob.kind)
        .map(|other| other.position);
    (bots.iter().copied().chain(other_mobs))
        .map(|at| apart(at, mob.position))
        .min()
}

/// How far the nearest of its own kind and band is from `mob`.
fn nearest_kin(mob: &MobView, mobs: &[MobView]) -> Option<i64> {
    (mobs.iter())
        .filter(|other| other.id != mob.id && other.kind == mob.kind && other.band == mob.band)
        .map(|other| apart(other.position, mob.position))
        .min()
}

/// How many mobs that aren't tested are alive at frame `n`.
fn others_alive(bout: &Bout, n: usize) -> u32 {
    let Some(frame) = bout.frames.get(n) else {
        return 0;
    };
    (frame.mobs.iter())
        .filter(|mob| !bout.tested.contains(&mob.id))
        .count() as u32
}
