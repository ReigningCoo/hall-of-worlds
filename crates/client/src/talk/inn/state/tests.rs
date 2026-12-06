use shared::spot::{CELL_SPAN, Spot};
use shared::tutorial::TALK_CELLS;

use super::{APPROACH, near_folk};

#[test]
fn folk_are_near_within_two_cells_any_way() {
    let at = Spot::middle_of((10, 10));
    assert!(near_folk(at, Spot::middle_of((12, 8))));
    assert!(!near_folk(at, Spot::middle_of((13, 10))));
}

#[test]
fn walking_up_stops_well_inside_talking_reach() {
    assert!(APPROACH < TALK_CELLS as u64 * CELL_SPAN as u64);
}
