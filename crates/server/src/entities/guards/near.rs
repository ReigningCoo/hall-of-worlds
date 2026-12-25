//! Who is near a gate: the players of the live area it is in.

use shared::dungeon::{Level, line_is_clear};

use super::super::cells_apart;
use crate::ServerWorld;
use crate::connections::{Client, Phase};

/// Further than this no one makes out a creature, in cells.
const SEEN_WITHIN: i64 = 64;

/// The players in a live area.
pub(super) struct Near {
    at: Vec<(i64, i64)>,
    /// Dark gates hold one of them back, so void creatures are there for
    /// everyone (owner).
    pub(super) held_back: bool,
}

impl Near {
    pub(super) fn of(clients: &[Client], area: u32) -> Self {
        let here = |client: &&Client| {
            let visit = client.visit.as_ref();
            client.phase == Phase::Playing
                && !client.is_gone()
                && visit.is_some_and(|visit| visit.is_wilderness() && visit.wild_area() == area)
        };
        let here: Vec<&Client> = clients.iter().filter(here).collect();
        Self {
            at: (here.iter().filter_map(|client| client.visit.as_ref()))
                .map(|visit| visit.position())
                .collect(),
            held_back: here.iter().any(|client| !client.past_dark_gates()),
        }
    }

    pub(super) fn players(&self) -> u32 {
        self.at.len() as u32
    }

    pub(super) fn places(&self) -> impl Iterator<Item = (i64, i64)> {
        self.at.iter().copied()
    }

    /// Whether one of them might see `cell`, whichever way they face.
    pub(super) fn see(&self, level: &Level, cell: (i64, i64)) -> bool {
        (self.at.iter())
            .any(|&at| cells_apart(at, cell) <= SEEN_WITHIN && line_is_clear(level, at, cell))
    }
}

/// The cell of World Gate `entrance`, on the copy of the planet nearest `x`.
pub(super) fn gate_cell(world: &ServerWorld, entrance: u8, x: i64) -> Option<(i64, i64)> {
    let (px, py) = world.gate_position(entrance)?;
    let wild = &world.wilderness.wild;
    let (gate_x, gate_y) = wild.centre_of(px, py);
    let width = wild.width();
    let turns = (x - gate_x + width / 2).div_euclid(width);
    Some((gate_x + turns * width, gate_y))
}
