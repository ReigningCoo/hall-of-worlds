use shared::poi::PoiKind;

use super::*;

#[test]
fn the_wilderness_keeps_its_look_as_the_player_walks() {
    let (here, there) = (MapPosition { x: 5, y: 7 }, MapPosition { x: 6, y: 7 });
    let seed = |kind, place| site_seed(Some(kind), place).at(&[]);
    let wild = LevelKind::Wilderness;
    assert_eq!(seed(wild, here), seed(wild, there));
    let castle = LevelKind::Poi(PoiKind::Castle);
    assert_ne!(seed(castle, here), seed(castle, there));
}
