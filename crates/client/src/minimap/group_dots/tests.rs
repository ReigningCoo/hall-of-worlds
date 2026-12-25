use shared::id::Id;
use shared::spot::Spot;

use super::super::overlay::wrap_of;
use super::super::projection::Projection;
use super::*;
use crate::common::GameView;

fn under(other_floor: Option<bool>, wrap: Option<i64>) -> Under {
    Under {
        projection: Projection {
            centre: (50.0, 50.0),
            middle: (50.0, 50.0),
            units_per_pixel: 0.1,
            right: Projection::NORTH_UP.0,
            down: Projection::NORTH_UP.1,
        },
        size: (100, 100),
        full_map: true,
        inside: None,
        mark: 1.0,
        other_floor,
        wrap,
    }
}

fn group(places: &[(u128, Spot)]) -> OwnGroup {
    OwnGroup {
        me: Some(Id::for_test(1)),
        places: places
            .iter()
            .map(|&(n, spot)| (Id::for_test(n), spot))
            .collect(),
        ..Default::default()
    }
}

#[test]
fn mates_on_a_level_are_dotted_in_their_cells() {
    // Units: a cell's middle at 240 × its place.
    let group = group(&[(2, Spot::new(480, 720)), (3, Spot::new(-240, 250))]);
    let marks = group_marks(&group, (0.0, 0.0), &under(None, None), false);
    assert_eq!(marks.rgb, GROUP_RGB);
    assert_eq!(marks.places, vec![(-1, 1), (2, 3)]);
}

#[test]
fn on_the_world_map_mates_are_points_the_near_way_round() {
    let group = group(&[(2, Spot::new(98, 5))]);
    let marks = group_marks(&group, (1.0, 0.0), &under(None, Some(100)), true);
    assert_eq!(marks.places, vec![(-2, 5)]);
}

#[test]
fn none_on_another_floor_nor_for_the_player() {
    let group = group(&[(2, Spot::new(0, 0))]);
    let shown = group_marks(&group, (0.0, 0.0), &under(Some(true), None), false);
    assert!(shown.places.is_empty());
    let me = self::group(&[(1, Spot::new(0, 0))]);
    let shown = group_marks(&me, (0.0, 0.0), &under(None, None), false);
    assert!(shown.places.is_empty());
}

#[test]
fn in_the_wilderness_mates_across_the_seam_are_the_near_way_round_in_cells() {
    // A planet 100 points round: 1,600 cells. A mate just west of the seam.
    let wrap = wrap_of(GameView::Dungeon, true, 100);
    assert_eq!(wrap, Some(1_600));
    let group = group(&[(2, Spot::middle_of((1_598, 5)))]);
    let marks = group_marks(&group, (3.0, 5.0), &under(None, wrap), false);
    assert_eq!(marks.places, vec![(-2, 5)]);
    // A site's cells and the Hall's go round no planet.
    assert_eq!(wrap_of(GameView::Dungeon, false, 100), None);
    assert_eq!(wrap_of(GameView::WorldMap, false, 100), Some(100));
}
