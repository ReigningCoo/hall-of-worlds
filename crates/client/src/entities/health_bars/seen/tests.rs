use shared::vitals::{CALM_AFTER, REFILL_TICKS};

use super::{Told, seconds};

#[test]
fn health_waits_then_refills_to_full() {
    let told = Told::new(500, CALM_AFTER, 100.0);
    let calm = 100.0 + seconds(CALM_AFTER);
    assert_eq!(told.share(100.0), 0.5);
    assert_eq!(told.share(calm), 0.5);
    let later = told.share(calm + seconds(REFILL_TICKS) / 4.0);
    assert!((later - 0.75).abs() < 1e-3);
    assert_eq!(told.share(calm + seconds(REFILL_TICKS)), 1.0);
}

#[test]
fn someone_seen_already_refilling_goes_on_at_once() {
    let told = Told::new(500, 0, 100.0);
    assert!((told.share(100.0 + seconds(REFILL_TICKS) / 4.0) - 0.75).abs() < 1e-3);
}
