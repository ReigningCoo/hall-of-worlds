use shared::dungeon::{Cell, Level};
use shared::trap::{Device, TrapAt, TrapPiece, TriggerItem};

use super::trap_at;

/// A corridor of floor along y = 1 from x = 1 to 4, walls round it, a door
/// at (5, 1).
fn corridor() -> Level {
    let mut level = Level::new(0, 0, 7, 3);
    for x in 1..=4 {
        level.set(x, 1, Cell::Floor);
    }
    level.set(5, 1, Cell::Door);
    level
}

#[test]
fn snares_and_triggers_go_on_the_ground_only() {
    let level = corridor();
    let snare = TrapPiece::Device(Device::Snare);
    assert_eq!(
        trap_at(snare, (2, 1), &level, (1, 1)),
        Some(TrapAt::Cell { x: 2, y: 1 })
    );
    assert_eq!(trap_at(snare, (2, 0), &level, (1, 1)), None);
    let plate = TrapPiece::Trigger(TriggerItem::PressurePlate);
    // A doorway is walked through, so a plate can go in it.
    assert_eq!(
        trap_at(plate, (5, 1), &level, (4, 1)),
        Some(TrapAt::Cell { x: 5, y: 1 })
    );
}

#[test]
fn an_arrow_trap_goes_on_a_wall_beside_the_cell_or_a_door() {
    let level = corridor();
    let arrows = TrapPiece::Device(Device::ArrowTrap);
    // The wall clicked: the open cell in front, nearest the player.
    assert_eq!(
        trap_at(arrows, (3, 0), &level, (1, 1)),
        Some(TrapAt::Wall {
            x: 3,
            y: 1,
            wall: (3, 0)
        })
    );
    // The floor clicked: the first wall beside it.
    assert_eq!(
        trap_at(arrows, (2, 1), &level, (1, 1)),
        Some(TrapAt::Wall {
            x: 2,
            y: 1,
            wall: (2, 0)
        })
    );
    assert_eq!(
        trap_at(arrows, (5, 1), &level, (4, 1)),
        Some(TrapAt::Door { x: 5, y: 1 })
    );
}
