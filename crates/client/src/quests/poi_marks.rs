//! The pois with a step of a quest taken that can be done now ("!"), and the
//! towns of givers waiting for a quest to be handed in ("?") or whose boss
//! the character has already killed or item found ("!"): for the world map and
//! the maps (owner); and the World Gates someone escorted waits by.

use bevy::prelude::*;
use shared::poi::ChunkPos;
use shared::protocol::{GateInfo, LogEntry, QuestState};
use std::collections::BTreeMap;

use super::step_places::{StepPlace, step_places};
use super::{MarkLook, QuestBook};
use crate::common::CurrentWorld;

/// How far from a World Gate, in world map points each way, someone waiting
/// is by it (the server's `MEET_GAP`).
const BY_GATE: i64 = 2;

/// What to mark each poi and World Gate with.
#[derive(Resource, Default, Debug, PartialEq)]
pub struct QuestPois {
    /// Pois, by their chunk.
    pub pois: BTreeMap<ChunkPos, MarkLook>,
    /// World Gates someone escorted waits by, by `GateInfo::entrance`.
    pub gates: BTreeMap<u8, MarkLook>,
}

/// Works them out again whenever the book or the world changes.
pub(super) fn find_quest_pois(
    book: Res<QuestBook>,
    world: Option<Res<CurrentWorld>>,
    mut pois: ResMut<QuestPois>,
) {
    if !book.is_changed() && !world.as_ref().is_some_and(|world| world.is_changed()) {
        return;
    }
    let gates = world.map_or_else(BTreeMap::new, |world| {
        gates_of(&book, &world.gates, world.surface.width())
    });
    pois.set_if_neq(QuestPois {
        pois: marks_of(&book),
        gates,
    });
}

/// What to mark each World Gate someone escorted waits by with, on a planet
/// `width` points round.
pub(super) fn gates_of(book: &QuestBook, gates: &[GateInfo], width: i64) -> BTreeMap<u8, MarkLook> {
    let mut marks = BTreeMap::new();
    let taken = |entry: &&LogEntry| entry.state == QuestState::Taken;
    for entry in book.entries.values().filter(taken) {
        for place in step_places(entry, book) {
            let StepPlace::Gate((x, y)) = place else {
                continue;
            };
            let beside = |gate: &&GateInfo| {
                let across = (gate.x - x).rem_euclid(width);
                across.min(width - across) <= BY_GATE && (gate.y - y).abs() <= BY_GATE
            };
            if let Some(gate) = gates.iter().find(beside) {
                marks.insert(gate.entrance, MarkLook::new(entry.kind, false));
            }
        }
    }
    marks
}

/// What to mark each poi with, from the character's quests.
pub(super) fn marks_of(book: &QuestBook) -> BTreeMap<ChunkPos, MarkLook> {
    let mut marks = BTreeMap::new();
    for entry in book.entries.values() {
        match entry.state {
            QuestState::Ready => {
                // "?" wins over "!" anywhere.
                marks.insert(entry.id.town, MarkLook::new(entry.kind, true));
            }
            QuestState::Taken => {
                for place in step_places(entry, book) {
                    if let StepPlace::Poi(chunk) = place {
                        marks
                            .entry(chunk)
                            .or_insert(MarkLook::new(entry.kind, false));
                    }
                }
            }
            _ => {}
        }
    }
    // A boss already dealt with, or an item found: its giver's town (owner).
    for ahead in &book.ahead {
        marks
            .entry(ahead.id.town)
            .or_insert(MarkLook::new(ahead.kind, false));
    }
    marks
}
