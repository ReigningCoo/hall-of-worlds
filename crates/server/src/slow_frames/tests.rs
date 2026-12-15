use std::time::{Duration, Instant};

use super::marks::Frame;
use super::split;

#[test]
fn nothing_said_before_a_frame_has_finished() {
    assert_eq!(split(None, Some(Instant::now())), "");
}

#[test]
fn the_frame_is_split_into_update_other_and_between() {
    let end = Instant::now();
    let frame = Frame {
        work: Duration::from_millis(300),
        update: Duration::from_millis(250),
        slowest: ("mobs", Duration::from_millis(200)),
        end,
    };
    assert_eq!(
        split(Some(frame), Some(end + Duration::from_millis(40))),
        ": Update 250 ms (slowest mobs 200 ms), other schedules 50 ms, between frames 40 ms"
    );
}
