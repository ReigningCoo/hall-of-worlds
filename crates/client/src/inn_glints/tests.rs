use shared::hall::{self, GATE_SPACING, INN_WAY_OFFSET, WALKWAY_ROWS};
use shared::inn;
use shared::protocol::{LevelInfo, LevelKind};

use super::targets::{Glint, glinting};

fn info(kind: LevelKind, index: u32) -> LevelInfo {
    LevelInfo {
        kind,
        ruined: false,
        building: false,
        index,
        levels: 2,
        basement: false,
        bounds: (0, -1, 64, WALKWAY_ROWS + 2),
        arrival: shared::spot::Spot::middle_of((1, 1)),
        entering_site: false,
        place_name: None,
        ground: Default::default(),
    }
}

#[test]
fn hall_glints_on_every_way_in_both_sides() {
    let glints = glinting(Some(&info(LevelKind::Hall { origin: 0 }, 0)));
    // One way in each side between each pair of gates.
    assert_eq!(glints.len(), 2 * (64 / GATE_SPACING) as usize);
    for (&(x, y), &glint) in &glints {
        assert_eq!(glint, Glint::WayIn);
        assert!(y == -1 || y == WALKWAY_ROWS);
        assert!(hall::inn_way(x, y).is_some());
    }
}

#[test]
fn hall_glints_follow_the_origin() {
    let glints = glinting(Some(&info(LevelKind::Hall { origin: 1 }, 0)));
    assert!(glints.contains_key(&(INN_WAY_OFFSET - 1, -1)));
    assert!(!glints.contains_key(&(INN_WAY_OFFSET, -1)));
}

#[test]
fn inn_way_out_glints_at_the_door_on_the_ground_floor_only() {
    let ground = glinting(Some(&info(LevelKind::Inn, inn::GROUND)));
    let (x, y) = inn::spots::ENTRANCE;
    assert_eq!(
        ground.into_iter().collect::<Vec<_>>(),
        vec![
            ((x, y - 2), Glint::WayOut),
            ((x, y - 1), Glint::WayOut),
            ((x, y), Glint::WayOut)
        ]
    );
    assert!(glinting(Some(&info(LevelKind::Inn, inn::GROUND + 1))).is_empty());
}

#[test]
fn nothing_glints_elsewhere() {
    assert!(glinting(None).is_empty());
    assert!(glinting(Some(&info(LevelKind::Wilderness, 0))).is_empty());
}
