//! The running count `measure` keeps over a bout's frames, and what it keeps
//! of each tested mob between frames (`Track`).

use crate::entities::arena_view::{Intention, MobView};

/// Health under this (per mille) counts as hurt.
const HURT: u16 = 400;
/// Health over this counts as hardly hurt.
const WELL: u16 = 600;
/// Changing back within this many ticks is a flip-flop.
const FLIP: u64 = 40;
/// Nothing changing for this many ticks with a target is being stuck.
const STUCK: u64 = 100;

/// What one tested mob is seen as at a frame, beyond itself.
pub(super) struct Seen {
    pub tick: u64,
    /// Whether a bot or a mob of another kind is within `measure::NEAR`.
    pub near: bool,
    /// How far its nearest kin is.
    pub kin: Option<i64>,
    /// Every bot's health added up, to see whether anyone is being hurt.
    pub bot_health: u32,
}

/// What is kept of one tested mob between frames.
#[derive(Default)]
pub(super) struct Track {
    last: Option<Intention>,
    before: Option<Intention>,
    switched: u64,
    /// The position, health and bots' health when something last changed.
    still: Option<((i64, i64), u16, u32, u64)>,
}

/// A bout added up for its tested mobs.
#[derive(Clone, Debug, Default)]
pub(super) struct Tally {
    pub tested: u32,
    pub alive: u32,
    pub seconds: f32,
    /// Mob-ticks with someone near, and those spent fighting.
    pub near: u32,
    pub engaged: u32,
    /// Mob-ticks hurt with someone near, and those spent getting away.
    pub hurt: u32,
    pub retreating: u32,
    /// Hardly-hurt mob-ticks spent getting away with someone near.
    pub held_off: u32,
    /// Distances to the nearest kin, added up, and how many.
    pub spread: u64,
    pub spread_seen: u32,
    pub switches: u32,
    pub flip_flops: u32,
    pub stuck: u32,
    /// Ticks spent at each intention, by `SLOTS` order of first being seen.
    pub doing: Vec<(Intention, u32)>,
    pub others_killed: u32,
    /// How much of their health the fighting bots lost at worst, per mille,
    /// averaged.
    pub bot_harm: u32,
}

impl Tally {
    /// Counts `mob` at one frame.
    pub(super) fn see(&mut self, track: &mut Track, mob: &MobView, seen: Seen) {
        let fighting = matches!(
            mob.doing,
            Some(Intention::Charge | Intention::BreakOut | Intention::Cast(_))
        );
        let away = mob.doing == Some(Intention::Retreat);
        if seen.near {
            self.near += 1;
            self.engaged += u32::from(fighting);
            if mob.health < HURT {
                self.hurt += 1;
                self.retreating += u32::from(away);
            }
            self.held_off += u32::from(away && mob.health > WELL);
        }
        if let Some(kin) = seen.kin {
            self.spread += kin as u64;
            self.spread_seen += 1;
        }
        if let Some(doing) = mob.doing {
            match self.doing.iter_mut().find(|(was, _)| *was == doing) {
                Some((_, ticks)) => *ticks += 1,
                None => self.doing.push((doing, 1)),
            }
            if track.last != Some(doing) {
                if track.last.is_some() {
                    self.switches += 1;
                    let back = track.before == Some(doing);
                    self.flip_flops += u32::from(back && seen.tick - track.switched < FLIP);
                }
                track.before = track.last;
                track.last = Some(doing);
                track.switched = seen.tick;
            }
        }
        self.watch_still(track, mob, &seen);
    }

    /// Counts a stretch of `STUCK` ticks with a target and nothing changing. Time
    /// at rest with no target is no part of one.
    fn watch_still(&mut self, track: &mut Track, mob: &MobView, seen: &Seen) {
        let now = (mob.position, mob.health, seen.bot_health);
        match track.still {
            Some((at, health, bots, since))
                if mob.target.is_some() && (at, health, bots) == now =>
            {
                if seen.tick - since >= STUCK {
                    self.stuck += 1;
                    track.still = Some((at, health, bots, seen.tick));
                }
            }
            _ => track.still = Some((now.0, now.1, now.2, seen.tick)),
        }
    }

    /// The share (per mille) of its intention-ticks the commonest took.
    pub(super) fn sameness(&self) -> u32 {
        let all: u32 = self.doing.iter().map(|(_, ticks)| ticks).sum();
        let most = self
            .doing
            .iter()
            .map(|(_, ticks)| *ticks)
            .max()
            .unwrap_or(0);
        (most * 1000).checked_div(all).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests;
