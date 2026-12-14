//! What the hover box calls a known trap or safety under the pointer:
//! "Lever", "Snare", "Trap" until identified, "Trapped door: Needle".

use bevy::prelude::*;
use shared::dungeon::{Level, Sight};
use shared::trap::{KnownTrap, SafetyKind, TrapAt};

use super::super::ground_hit::Ground;
use super::super::mesh::WallFace;
use super::super::picking::floor_cell;
use super::picking::safety_clicked;
use crate::traps::KnownTraps;

/// The name of the safety or trap under the pointer, if any.
pub(in crate::dungeon_map) fn hovered_trap(
    ray: Ray3d,
    (known, level, seen): (&KnownTraps, &Level, &Sight),
    solid_faces: &[WallFace],
    ground: Ground,
) -> Option<String> {
    let traps = (&known.0[..], level, seen);
    if let Some((x, y)) = safety_clicked(ray, traps, solid_faces, ground) {
        let (_, safety) = known.safety_at(x, y)?;
        return Some(safety_name(safety.kind).to_owned());
    }
    let (x, y) = floor_cell(ray, ground)?;
    let trap = known.at(x, y).filter(|_| seen.is_seen(x, y))?;
    Some(trap_name(trap))
}

/// A trap's name, by where it is set.
fn trap_name(trap: &KnownTrap) -> String {
    let name = trap.piece.map_or("Trap", |piece| piece.name());
    match trap.at {
        TrapAt::Door { .. } => format!("Trapped door: {name}"),
        TrapAt::Chest { .. } => format!("Trapped chest: {name}"),
        TrapAt::Cell { .. } | TrapAt::Wall { .. } => name.to_owned(),
    }
}

fn safety_name(kind: SafetyKind) -> &'static str {
    match kind {
        SafetyKind::Lever => "Lever",
        SafetyKind::Lock(_) => "Lock",
        SafetyKind::HeatCatch => "Heat Catch",
        SafetyKind::Hole => "Hole",
        SafetyKind::Sky(_) => "Trap",
        SafetyKind::Puzzle => "Puzzle",
    }
}
