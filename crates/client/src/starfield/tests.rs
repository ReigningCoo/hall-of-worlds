use shared::poi::PoiKind;
use shared::protocol::LevelKind;

use super::place::shows_stars;

#[test]
fn stars_only_round_the_hall_and_the_inn() {
    assert!(shows_stars(LevelKind::Hall { origin: 0 }));
    assert!(shows_stars(LevelKind::Hall { origin: -7 }));
    assert!(shows_stars(LevelKind::Inn));
    assert!(!shows_stars(LevelKind::Wilderness));
    assert!(!shows_stars(LevelKind::Poi(PoiKind::Town)));
}
