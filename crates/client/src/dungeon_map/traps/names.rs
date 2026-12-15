//! What the hover box calls a known trap, safety or puzzle part under the
//! pointer: "Lever", "Snare", "Trap" until identified, "Trapped door:
//! Needle", a puzzle trap "Snare, safety of 3 parts", a part "Lever (up)"
//! and, once Detect Traps has told, "Lever (up), works: Snare".

use bevy::prelude::*;
use shared::dungeon::{Level, Sight};
use shared::trap::{KnownPart, KnownTrap, PartKind, PartState, SafetyKind, TrapAt};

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
    let traps = (known, level, seen);
    if let Some(((x, y), part)) = safety_clicked(ray, traps, solid_faces, ground) {
        if part {
            return Some(part_name(known.part_at(x, y)?, known));
        }
        let (_, safety) = known.safety_at(x, y)?;
        return Some(safety_name(safety.kind).to_owned());
    }
    let (x, y) = floor_cell(ray, ground)?;
    let trap = known.at(x, y).filter(|_| seen.is_seen(x, y))?;
    Some(trap_name(trap))
}

/// A trap's name, by where it is set, with its puzzle's parts if known.
fn trap_name(trap: &KnownTrap) -> String {
    let name = plain_name(trap);
    match trap.safety.map_or(0, |safety| safety.parts) {
        0 => name,
        parts => format!("{name}, safety of {parts} parts"),
    }
}

fn plain_name(trap: &KnownTrap) -> String {
    let name = trap.piece.map_or("Trap", |piece| piece.name());
    match trap.at {
        TrapAt::Door { .. } => format!("Trapped door: {name}"),
        TrapAt::Chest { .. } => format!("Trapped chest: {name}"),
        TrapAt::Cell { .. } | TrapAt::Wall { .. } => name.to_owned(),
    }
}

/// A part's name and state, and the trap it works once known: by name if
/// on this level, else "a trap elsewhere".
fn part_name(part: &KnownPart, known: &KnownTraps) -> String {
    let on = part.now == PartState::On;
    let name = match part.kind {
        PartKind::Lever => ["Lever (down)", "Lever (up)"][usize::from(on)],
        PartKind::Wheel => ["Wheel (handle up)", "Wheel (handle right)"][usize::from(on)],
        PartKind::FloorStone => ["Floor stone (raised)", "Floor stone (sunk)"][usize::from(on)],
    };
    let Some(id) = part.trap else {
        return name.to_owned();
    };
    match known.by_id(id) {
        Some(trap) => format!("{name}, works: {}", plain_name(trap)),
        None => format!("{name}, works a trap elsewhere"),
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
