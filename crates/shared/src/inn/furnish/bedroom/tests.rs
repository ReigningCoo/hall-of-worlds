use std::collections::BTreeSet;

use crate::dungeon::{Cell, Level};
use crate::furniture::{Furniture, Piece, free_for_bench};
use crate::inn::{InnRoom, RoomKind, UPSTAIRS, level, rooms};

fn neighbours((x, y): (i64, i64)) -> [(i64, i64); 4] {
    [(x, y - 1), (x + 1, y), (x, y + 1), (x - 1, y)]
}

/// The free floor of `room` (one rect) walked to from its door.
fn reached(level: &Level, room: &InnRoom, door: (i64, i64)) -> BTreeSet<(i64, i64)> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![door];
    while let Some(cell) = stack.pop() {
        for next in neighbours(cell) {
            let free = room.contains(next.0, next.1) && free_for_bench(level, next);
            if free && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    seen
}

/// As `KeptSpots::of` takes them (any bedroom, not only own rooms): beds in
/// (y, x) order, each a free cell beside it not taken, by the door first.
fn kept(level: &Level, room: &InnRoom, beds: &[&Piece], door: (i64, i64)) -> Vec<(i64, i64)> {
    let mut beds = beds.to_vec();
    beds.sort_by_key(|piece| (piece.at.1, piece.at.0));
    let mut taken = Vec::new();
    for bed in beds {
        let mut near: Vec<_> = (bed.cells().flat_map(neighbours))
            .filter(|&c| !bed.covers(c) && room.contains(c.0, c.1))
            .filter(|&c| free_for_bench(level, c) && !taken.contains(&c))
            .collect();
        let by_door = |(x, y): (i64, i64)| (x - door.0).abs() <= 1 && (y - door.1).abs() <= 1;
        near.sort_by_key(|&(x, y)| (!by_door((x, y)), y, x));
        taken.push(*near.first().expect("a free cell beside every bed"));
    }
    taken
}

/// Every bedroom, of every tier and turned every way: 2 beds in the
/// smallest and one more each tier up, a free cell beside each for a kept
/// hireling, room left to wait in, and a way from the door to every piece.
#[test]
fn every_bedroom_keeps_its_hirelings_and_a_way_to_everything() {
    let up = level(UPSTAIRS).expect("upstairs").level;
    let mut sides = BTreeSet::new();
    for room in rooms(UPSTAIRS) {
        let (RoomKind::Bedroom { tier } | RoomKind::OwnRoom { tier }) = room.kind else {
            continue;
        };
        let door = room.door.expect("a door");
        assert_eq!(up.cell(door.0, door.1), Cell::Door);
        sides.insert((tier, door.0 - room.rects[0].x, door.1 - room.rects[0].y));
        let pieces: Vec<Piece> = (up.furniture())
            .filter(|piece| room.contains(piece.at.0, piece.at.1))
            .copied()
            .collect();
        let beds: Vec<&Piece> = (pieces.iter())
            .filter(|piece| matches!(piece.furniture, Furniture::Bed { .. }))
            .collect();
        assert_eq!(beds.len(), usize::from(tier) + 1, "{room:?}");
        let kept = kept(&up, &room, &beds, door);
        let reached = reached(&up, &room, door);
        for piece in &pieces {
            let beside = piece.cells().flat_map(neighbours);
            assert!(
                beside.into_iter().any(|c| reached.contains(&c)),
                "{piece:?}"
            );
        }
        assert!(kept.iter().all(|cell| reached.contains(cell)));
        // Waiting, with every bed kept: free cells not just inside the door
        // nor kept for a hireling.
        let waiting = (reached.iter())
            .filter(|&&(x, y)| (x - door.0).abs() + (y - door.1).abs() > 1)
            .filter(|cell| !kept.contains(cell))
            .count();
        // A Simple Room has one cell to wait on (owner's layout, 2026-12-18).
        let least = if tier == 1 { 1 } else { 2 };
        assert!(waiting >= least, "{waiting} to wait in {room:?}");
    }
    // Rooms of every tier with their doors on different sides were checked.
    assert!(sides.len() >= 8, "{sides:?}");
}
