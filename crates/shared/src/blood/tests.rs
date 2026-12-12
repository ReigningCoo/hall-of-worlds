use super::*;
use crate::combat::DamageType;
use crate::spot::Spot;
use crate::vitals::Points;

#[test]
fn only_sharp_harm_bleeds() {
    assert!(bleeds(DamageType::Cut));
    assert!(bleeds(DamageType::Stab));
    assert!(!bleeds(DamageType::Blunt));
}

#[test]
fn a_minute_a_point_at_most_thirty() {
    let spot = BloodSpot::from_harm(Spot::new(0, 0), Points::whole(3), 100);
    assert_eq!(spot.lasts, 3 * TICKS_PER_POINT);
    assert_eq!(spot.left(100 + TICKS_PER_POINT), 2 * TICKS_PER_POINT);
    let big = BloodSpot::from_harm(Spot::new(0, 0), Points::whole(500), 0);
    assert_eq!(big.lasts, MOST_LASTS);
    assert!(big.faded(MOST_LASTS));
}

#[test]
fn bigger_harm_bigger_spot() {
    let one = BloodSpot::from_harm(Spot::new(0, 0), Points::whole(1), 0);
    let ten = BloodSpot::from_harm(Spot::new(0, 0), Points::whole(10), 0);
    assert_eq!(one.size, 20);
    assert!(ten.size > one.size);
    let huge = BloodSpot::from_harm(Spot::new(0, 0), Points::whole(10_000), 0);
    assert_eq!(huge.size, MOST_RADIUS);
}

#[test]
fn close_spots_merge_far_ones_do_not() {
    let mut blood = Blood::default();
    blood.spill(Spot::new(0, 0), Points::whole(1), 0);
    blood.spill(Spot::new(10, 5), Points::whole(1), 0);
    assert_eq!(blood.spots().len(), 1);
    let merged = blood.spots()[0];
    assert_eq!(merged.at, Spot::new(0, 0));
    assert_eq!(merged.lasts, 2 * TICKS_PER_POINT);
    // 20² + 20² is about 28².
    assert_eq!(merged.size, 28);
    blood.spill(Spot::new(MERGE_UNITS, 0), Points::whole(1), 0);
    assert_eq!(blood.spots().len(), 2);
}

#[test]
fn merging_adds_time_left_up_to_the_cap() {
    let mut blood = Blood::default();
    blood.spill(Spot::new(0, 0), Points::whole(20), 0);
    // Half its time gone, 20 more points: 10 + 20 minutes, the cap.
    blood.spill(Spot::new(0, 0), Points::whole(20), 10 * TICKS_PER_POINT);
    let spot = blood.spots()[0];
    assert_eq!(spot.made, 10 * TICKS_PER_POINT);
    assert_eq!(spot.lasts, MOST_LASTS);
    blood.spill(Spot::new(0, 0), Points::whole(20), 11 * TICKS_PER_POINT);
    assert_eq!(blood.spots()[0].lasts, MOST_LASTS);
}

#[test]
fn faded_spots_are_forgotten() {
    let mut blood = Blood::default();
    blood.spill(Spot::new(0, 0), Points::whole(1), 0);
    blood.spill(Spot::new(500, 0), Points::whole(2), 0);
    assert!(!blood.age(TICKS_PER_POINT - 1));
    assert!(blood.age(TICKS_PER_POINT));
    assert_eq!(blood.spots().len(), 1);
    assert!(blood.age(2 * TICKS_PER_POINT));
    assert!(blood.is_empty());
}

#[test]
fn no_harm_no_blood_and_a_cap_on_spots() {
    let mut blood = Blood::default();
    blood.spill(Spot::new(0, 0), Points::ZERO, 0);
    assert!(blood.is_empty());
    for index in 0..MOST_SPOTS as i64 + 3 {
        blood.spill(Spot::new(index * 100, 0), Points::whole(1), index as u64);
    }
    assert_eq!(blood.spots().len(), MOST_SPOTS);
}
