use crate::connections::tests::{TestClient, enter_a_room};

/// Three steps east, the first taken at once and two waiting (a step costs
/// 5 ticks), with time only passing as the test says.
fn three_steps_east(test: &mut TestClient) -> (i64, i64) {
    enter_a_room(test);
    test.time_passes = false;
    let before = test.client.visit.as_ref().unwrap().position();
    let east = (1, 0);
    test.steps(&[east, east, east]);
    assert_eq!(test.client.waiting.len(), 2);
    before
}

#[test]
fn a_slow_frame_takes_every_step_its_time_allowed() {
    let mut test = TestClient::new();
    let before = three_steps_east(&mut test);
    // One frame of 10 ticks: both waiting steps were due within it.
    test.world.action_clock.advance(10);
    test.send(&[]);
    assert!(test.client.waiting.is_empty());
    let after = test.client.visit.as_ref().unwrap().position();
    assert_eq!(after, (before.0 + 3, before.1));
    assert_eq!(test.client.served_at, None);
}

#[test]
fn a_step_due_after_the_frame_still_waits() {
    let mut test = TestClient::new();
    three_steps_east(&mut test);
    // 7 ticks: the second step was due at 5, the third not until 10.
    test.world.action_clock.advance(7);
    test.send(&[]);
    assert_eq!(test.client.waiting.len(), 1);
    // It is served from where the second was taken, not from this frame.
    test.world.action_clock.advance(3);
    test.send(&[]);
    assert!(test.client.waiting.is_empty());
}

#[test]
fn standing_about_saves_nothing_up() {
    let mut test = TestClient::new();
    enter_a_room(&mut test);
    test.time_passes = false;
    test.world.action_clock.advance(100);
    test.send(&[]);
    let east = (1, 0);
    test.steps(&[east, east, east]);
    // Only the first at once, however long it stood.
    assert_eq!(test.client.waiting.len(), 2);
}
