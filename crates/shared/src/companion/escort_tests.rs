//! Escortees' patience and impatience, and their gifts' wage.

use super::Companion;
use super::escort::{
    ESCORT_GIFT_WAGE, IMPATIENCE_EVERY, IMPATIENCE_FALL, LEAST_PATIENCE, impatience_fall, patience,
};
use crate::id::Id;
use crate::protocol::CharacterId;

#[test]
fn patience_is_twice_the_way_home_at_least_the_least() {
    assert_eq!(patience(0), LEAST_PATIENCE);
    let far = patience(100_000);
    assert!(far > LEAST_PATIENCE);
    // Twice the way: a point further adds twice its time, roughly.
    assert!(patience(200_000) > far);
}

#[test]
fn morale_falls_a_step_every_few_minutes_past_patience() {
    let p = 1000;
    assert_eq!(impatience_fall(0, p, p), 0);
    assert_eq!(impatience_fall(p, p + IMPATIENCE_EVERY - 1, p), 0);
    assert_eq!(
        impatience_fall(p + IMPATIENCE_EVERY - 1, p + IMPATIENCE_EVERY, p),
        IMPATIENCE_FALL
    );
    assert_eq!(
        impatience_fall(0, p + 3 * IMPATIENCE_EVERY, p),
        3 * IMPATIENCE_FALL
    );
    // Never more than all of it.
    assert_eq!(impatience_fall(0, u64::MAX / 2, 0), 100);
}

#[test]
fn an_escortees_gifts_count_against_a_common_wage() {
    let owner = CharacterId(Id::NOBODY);
    let escort = Companion::escort(Id::NOBODY, owner, "Tom".into());
    assert_eq!(escort.gift_wage(), ESCORT_GIFT_WAGE);
    let hireling = Companion::hireling(Id::NOBODY, owner, "Ann".into(), Default::default());
    assert_eq!(hireling.gift_wage(), hireling.pay.wage);
}
