use super::*;
use shared::poi::PoiKind;
use shared::protocol::{LevelInfo, LevelKind};

fn place(kind: PoiKind, index: u32, building: bool) -> CurrentDungeon {
    let mut dungeon = CurrentDungeon::default();
    dungeon.enter(LevelInfo {
        kind: LevelKind::Poi(kind),
        ruined: false,
        building,
        index,
        levels: 3,
        basement: false,
        bounds: (0, 0, 9, 9),
        arrival: shared::spot::Spot::middle_of((1, 1)),
        entering_site: true,
        place_name: None,
        ground: Default::default(),
    });
    dungeon
}

fn floors(dungeon: &CurrentDungeon, others: &OtherLevels) -> Vec<Transform> {
    let heights = DrawnGround::default();
    let floors = casting_floors(dungeon, others, &heights, OtherFloorLooks::STOREY);
    floors.into_iter().map(|(_, place)| place).collect()
}

#[test]
fn caves_cast_nothing() {
    let others = OtherLevels::default();
    assert!(floors(&place(PoiKind::RockCave, 0, false), &others).is_empty());
    assert_eq!(floors(&place(PoiKind::Farm, 0, false), &others).len(), 1);
}

#[test]
fn storeys_not_known_cast_nothing() {
    let others = OtherLevels::default();
    let own = floors(&place(PoiKind::StoneTower, 0, true), &others);
    assert_eq!(own, vec![Transform::default()]);
}

#[test]
fn storeys_stand_on_one_another_without_a_gap() {
    use crate::dungeon_map::WALL_HEIGHT;
    let storey = OtherFloorLooks::STOREY;
    let (first, second) = (casting_place(1, storey), casting_place(2, storey));
    assert!((first.translation.y - WALL_HEIGHT).abs() < 0.01);
    let top = first.translation.y + first.scale.y * WALL_HEIGHT;
    assert!(top >= second.translation.y - 0.01);
}
