use super::*;

/// Asks every second from `from` to `to` seconds after `start`: when it was
/// first too long, if it was.
fn first_too_long(silence: &mut Silence, start: Instant, from: u64, to: u64) -> Option<u64> {
    (from..=to).find(|&second| silence.too_long_at(start + Duration::from_secs(second)))
}

#[test]
fn a_server_not_heard_for_the_limit_is_silent() {
    let mut silence = Silence::new(SILENT_AFTER);
    let start = silence.heard;
    assert_eq!(first_too_long(&mut silence, start, 0, 60), Some(30));
    // Heard again on the way: counted from then.
    let mut silence = Silence::new(SILENT_AFTER);
    let start = silence.heard;
    assert_eq!(first_too_long(&mut silence, start, 0, 20), None);
    silence.heard = start + Duration::from_secs(20);
    assert_eq!(first_too_long(&mut silence, start, 21, 60), Some(50));
}

#[test]
fn time_this_side_was_held_up_does_not_count() {
    let mut silence = Silence::new(SILENT_AFTER);
    let start = silence.heard;
    assert_eq!(first_too_long(&mut silence, start, 0, 20), None);
    // Asleep for an hour.
    let woke = 3600;
    assert_eq!(
        first_too_long(&mut silence, start, woke, woke + 60),
        Some(woke + 30)
    );
}
