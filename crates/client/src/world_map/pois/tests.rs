use super::*;

#[test]
fn pois_are_shown_only_as_far_as_the_server_sends() {
    const { assert!(RANGE <= shared::protocol::WORLD_MAP_SIGHT) };
}

#[test]
fn only_models_no_poi_shows_go_and_only_once_there_are_many() {
    let shape = |variety| PoiShape {
        kind: PoiKind::RockCave,
        look: PoiLook::Oasis { pools: 1 },
        variety,
    };
    let mut store = PoiMeshes::default();
    for variety in 0..3 {
        let PoiShape { kind, look, .. } = shape(variety);
        store
            .meshes
            .insert((kind, look, variety), ModelMeshes::default());
    }
    store.tidy(3, || vec![shape(1)]);
    assert_eq!(store.meshes.len(), 3);
    store.tidy(2, || vec![shape(1)]);
    let left: Vec<u64> = store
        .meshes
        .keys()
        .map(|&(_, _, variety)| variety)
        .collect();
    assert_eq!(left, [1]);
}
