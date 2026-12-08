//! `SpellCast`: a cast under way on whoever casts it (the player or anyone
//! seen), from the server's `CastNews`: its moves, when each beat resolved
//! and when it was over.

use bevy::prelude::*;
use shared::spell::Beat;

use super::moves::{Move, moves};
use super::release::release_seconds;

/// Seconds a chained move waits at least after the one before it began, so
/// wheres resolved on the same tick are each seen.
const CHAIN_GAP: f32 = 0.1;

/// A cast's gestures under way (animation plan PR 5).
#[derive(Component, Clone, Debug, PartialEq)]
pub(in crate::animation) struct SpellCast {
    pub moves: Vec<Move>,
    /// When each beat resolved, by its place in the spell's beats.
    pub told: Vec<Option<f32>>,
    pub begun: f32,
    /// When it was over: done, stopped or fizzled.
    pub over: Option<f32>,
}

impl SpellCast {
    pub fn new(beats: &[Beat], now: f32) -> Self {
        Self {
            moves: moves(beats),
            told: vec![None; beats.len()],
            begun: now,
            over: None,
        }
    }

    /// The beat at `beat` resolved at `now` (once).
    pub fn tell(&mut self, beat: usize, now: f32) {
        if let Some(slot @ None) = self.told.get_mut(beat) {
            *slot = Some(now);
        }
    }

    pub fn end(&mut self, now: f32) {
        self.over.get_or_insert(now);
    }

    /// When each move is released: as its first beat told resolved, a
    /// chained one no sooner than the one before has been sent.
    pub(super) fn released(&self) -> Vec<Option<f32>> {
        let mut times: Vec<Option<f32>> = Vec::with_capacity(self.moves.len());
        for (at, one) in self.moves.iter().enumerate() {
            let told = (one.beats.iter())
                .filter_map(|&beat| self.told.get(beat).copied().flatten())
                .reduce(f32::min);
            let before = at.checked_sub(1).and_then(|before| {
                let time = times[before]?;
                let release = self.moves[before].release;
                Some(time + release_seconds(release) + CHAIN_GAP)
            });
            let time = match (told, before) {
                (Some(told), Some(before)) if one.chained => Some(told.max(before)),
                _ => told,
            };
            times.push(time);
        }
        times
    }
}
