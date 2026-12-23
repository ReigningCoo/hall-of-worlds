use super::HealthSeen;
use crate::vitals::{CALM_AFTER, Limits, Points, REFILL_TICKS, Vitals};

fn limits() -> Limits {
    Limits {
        health: 40,
        mana: 10,
        refill: REFILL_TICKS,
        ..Limits::default()
    }
}

#[test]
fn someone_unhurt_is_full() {
    assert_eq!(
        HealthSeen::of(&Vitals::default(), limits(), 500),
        HealthSeen::FULL
    );
}

#[test]
fn someone_hurt_waits_to_refill_then_refills() {
    let mut vitals = Vitals::default();
    vitals.hurt(Points::whole(20), limits(), 1_000, 0);
    let seen = |now| HealthSeen::of(&vitals, limits(), now);
    let calm = CALM_AFTER as u16;
    assert_eq!((seen(1_000).left, seen(1_000).calm_in), (500, calm));
    // Seen halfway through the wait, half of it is left.
    let half = HealthSeen {
        left: 500,
        calm_in: calm / 2,
    };
    assert_eq!(seen(1_000 + CALM_AFTER / 2), half);
    // Refilling: a tenth of the way from empty to full in a tenth of the time.
    let later = seen(1_000 + CALM_AFTER + REFILL_TICKS / 10);
    assert_eq!((later.left, later.calm_in), (600, 0));
}
