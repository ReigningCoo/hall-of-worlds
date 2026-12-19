use shared::dungeon::Cell;
use shared::rng::Seed;
use std::collections::BTreeSet;

use super::*;

#[test]
fn water_is_only_under_the_sky_in_open_air_places() {
    assert!(!under_sky(Cell::Water, false));
    assert!(under_sky(Cell::Water, true));
    assert!(under_sky(Cell::Ground, false));
    assert!(!under_sky(Cell::Floor, true));
}

#[test]
fn lights_come_on_over_about_an_hour() {
    let seed = Seed::new(5);
    let delays: BTreeSet<u64> = (0..100).map(|id| lights_delay(seed, (3, 4), id)).collect();
    assert!(delays.iter().all(|&delay| delay < LIGHTS_SPREAD_MINUTES));
    assert!(delays.len() > 30, "{delays:?}");
    // The same for everyone, and different in another town.
    assert_eq!(lights_delay(seed, (3, 4), 9), lights_delay(seed, (3, 4), 9));
    let elsewhere =
        (0..100).filter(|&id| lights_delay(seed, (3, 4), id) != lights_delay(seed, (9, 4), id));
    assert!(elsewhere.count() > 50);
}

#[test]
fn lightning_whites_out_the_night_and_never_darkens_the_day() {
    let night = OutsideLight {
        light: Vec3::splat(0.05),
        travel: Vec2::ZERO,
    };
    assert_eq!(night.in_flash(1.0), FLASH_LIGHT);
    assert_eq!(night.in_flash(0.0), Vec3::splat(0.05));
    let day = OutsideLight {
        light: Vec3::splat(1.5),
        travel: Vec2::ZERO,
    };
    assert!(day.in_flash(1.0).cmpge(Vec3::splat(1.5)).all());
}
