//! `Glance`: what a mob sees each tick, to wake it when that sharpens.

use shared::dungeon::Level;

use super::super::alert::in_view;
use super::super::{Mob, Spot, cells_apart};

/// How near the nearest one in view is, in bands of cells: crossing into a
/// nearer band wakes it. The bands hold the distances its rules care about
/// (friends 2, strangers 5, enemies 10 for a timid one).
const BANDS: [i64; 8] = [1, 2, 3, 5, 7, 10, 14, 20];

/// How many a mob has in view, and how near the nearest is (`BANDS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Glance {
    pub(super) seen: u16,
    pub(super) nearest: u8,
}

impl Default for Glance {
    /// Nobody in view.
    fn default() -> Self {
        Self {
            seen: 0,
            nearest: BANDS.len() as u8,
        }
    }
}

impl Glance {
    /// What `mob` sees now of `creatures` (players and other mobs).
    pub(super) fn of(mob: &Mob, level: &Level, creatures: &[Spot]) -> Self {
        let mut glance = Self::default();
        let in_sight = (creatures.iter())
            .filter(|spot| spot.id != mob.id)
            .filter(|spot| in_view(mob, level, spot));
        for spot in in_sight {
            glance.seen = glance.seen.saturating_add(1);
            glance.nearest = glance
                .nearest
                .min(band(cells_apart(mob.position, spot.position)));
        }
        glance
    }

    /// Whether `now` gives something new to think about: more in view, or
    /// someone in a nearer band.
    pub(super) fn sharper(self, now: Self) -> bool {
        now.seen > self.seen || now.nearest < self.nearest
    }
}

/// Which band `apart` cells falls in.
pub(super) fn band(apart: i64) -> u8 {
    BANDS
        .iter()
        .position(|&most| apart <= most)
        .unwrap_or(BANDS.len()) as u8
}
