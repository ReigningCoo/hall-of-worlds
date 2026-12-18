use std::collections::BTreeSet;

use crate::dungeon::Cell;
use crate::inn::{RoomKind, UPSTAIRS, level, rooms};

#[test]
fn two_spare_rooms_locked_empty_and_reached_through_their_corridors() {
    let up = level(UPSTAIRS).expect("upstairs").level;
    let spare: Vec<_> = (rooms(UPSTAIRS).into_iter())
        .filter(|room| room.kind == RoomKind::Spare)
        .collect();
    assert_eq!(spare.len(), 2);
    // The north one is the larger.
    let (north, south) = (&spare[0], &spare[1]);
    assert!(north.rects[0].y < south.rects[0].y);
    assert!(north.area() > south.area());
    assert!(!RoomKind::Spare.is_public());
    let open = up.with_all_doors_open();
    for room in &spare {
        let door = room.door.expect("a door");
        assert_eq!(up.cell(door.0, door.1), Cell::Door);
        assert!(up.is_locked(door.0, door.1));
        // Through the door, the corridor leads into the whole room, and
        // only into it.
        let mut seen = BTreeSet::from([door]);
        let mut stack = vec![door];
        while let Some((x, y)) = stack.pop() {
            for (dx, dy) in [(0, -1), (1, 0), (0, 1), (-1, 0)] {
                let next = (x + dx, y + dy);
                let inside = room.contains(next.0, next.1);
                if inside && open.is_walkable(next.0, next.1) && seen.insert(next) {
                    stack.push(next);
                }
            }
        }
        assert_eq!(seen.len() as i64, room.area() + 1);
        // Its corridor is 1 wide.
        assert_eq!(room.rects[1].width, 1);
        for rect in &room.rects {
            for y in rect.y..rect.y + rect.height {
                for x in rect.x..rect.x + rect.width {
                    assert!(up.furniture_at(x, y).is_none(), "{x}, {y}");
                    assert_eq!(up.room(x, y), Some(room.id));
                }
            }
        }
        let decor = up.decor().flat_map(|decor| decor.cells());
        assert!(decor.filter(|&(x, y)| room.contains(x, y)).count() == 0);
        // A wall at least 1 thick against every other room.
        for rect in &room.rects {
            for y in rect.y - 1..=rect.y + rect.height {
                for x in rect.x - 1..=rect.x + rect.width {
                    let other = up.room(x, y).is_some_and(|id| id != room.id);
                    assert!(!other, "{x}, {y}");
                }
            }
        }
    }
}
