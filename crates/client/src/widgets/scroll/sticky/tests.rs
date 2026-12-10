use super::sticky_offset;
use crate::widgets::scroll::anchor::anchored_place;

#[test]
fn a_header_below_the_top_stays_where_it_is() {
    assert_eq!(sticky_offset(150.0, 30.0, 100.0, 0.0, 400.0), 0.0);
}

#[test]
fn a_header_scrolled_past_the_top_sticks_there() {
    // Laid out 40 above the area's top: moved down by 40.
    assert_eq!(sticky_offset(60.0, 30.0, 100.0, 0.0, 400.0), 40.0);
}

#[test]
fn a_header_sticks_under_those_of_the_rows_it_is_in() {
    // Two headers of 30 above it: it sticks 60 below the top.
    assert_eq!(sticky_offset(60.0, 30.0, 100.0, 60.0, 400.0), 100.0);
}

#[test]
fn a_header_goes_with_the_end_of_its_row() {
    // Its row ends at 120: the header's bottom stays there.
    assert_eq!(sticky_offset(0.0, 30.0, 100.0, 0.0, 120.0), 90.0);
    // Its row is all but gone: it stays as laid out, never moving up.
    assert_eq!(sticky_offset(0.0, 30.0, 100.0, 0.0, 20.0), 0.0);
}

#[test]
fn an_anchor_brings_a_header_back_where_it_was() {
    // A row above it closed: it is 200 higher, so the area goes 200 back.
    assert_eq!(anchored_place(500.0, 100.0, 300.0, 1000.0), 300.0);
    // Never past either end.
    assert_eq!(anchored_place(50.0, 100.0, 300.0, 1000.0), 0.0);
    assert_eq!(anchored_place(900.0, 400.0, 100.0, 1000.0), 1000.0);
}
