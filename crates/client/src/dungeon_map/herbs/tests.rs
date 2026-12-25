use super::draw::patch_seed;
use super::{HERB_STAGES, shown_stage};
use crate::common::MapPosition;

#[test]
fn shifting_goes_round_the_stages() {
    assert_eq!(shown_stage(1, 0), 1);
    assert_eq!(shown_stage(4, 0), 4);
    assert_eq!(shown_stage(3, 1), 4);
    assert_eq!(shown_stage(4, 1), 1);
    for stage in 1..=4 {
        assert_eq!(shown_stage(stage, HERB_STAGES), stage);
    }
}

#[test]
fn a_wild_patch_looks_the_same_wherever_the_player_is() {
    let (here, there) = (MapPosition { x: 5, y: 7 }, MapPosition { x: 6, y: 7 });
    let wild = |place, at| patch_seed(true, place, at);
    assert_eq!(wild(here, (90, 120)), wild(there, (90, 120)));
    assert_ne!(wild(here, (90, 120)), wild(here, (91, 120)));
    // On a site the place on the world map tells it from other sites.
    let site = |place| patch_seed(false, place, (9, 12));
    assert_ne!(site(here), site(there));
}
