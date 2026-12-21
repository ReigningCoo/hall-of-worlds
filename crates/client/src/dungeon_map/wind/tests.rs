use bevy::prelude::*;
use shared::weather::WeatherSample;

use super::parting::{Standing, parting};
use super::strength::{TREES_FROM, looks_like, wind_of};
use crate::dungeon_map::sight_lines::MOST_PARTING;

fn weather(cover: f64, rain: f64) -> Option<WeatherSample> {
    Some(WeatherSample { cover, rain })
}

#[test]
fn grass_always_sways_a_little_and_most_in_a_storm() {
    let calm = wind_of(weather(0.0, 0.0), None, false);
    let storm = wind_of(weather(1.0, 1.0), None, false);
    assert!(calm.grass > 0.0 && calm.grass < 0.3);
    assert!((storm.grass - 1.0).abs() < 1e-6);
    assert_eq!(calm.towards, Vec2::X, "the sky drifts east");
}

#[test]
fn trees_are_still_on_calm_days_and_lean_in_strong_wind() {
    assert_eq!(wind_of(weather(0.0, 0.0), None, false).trees, 0.0);
    assert_eq!(wind_of(None, Some(TREES_FROM), false).trees, 0.0);
    let rainy = wind_of(weather(1.0, 0.6), None, false);
    assert!(rainy.trees > 0.0 && rainy.trees < 1.0);
    assert!(rainy.trees < rainy.grass, "trees sway less than grass");
    assert!((wind_of(None, Some(1.0), false).trees - 1.0).abs() < 1e-6);
}

#[test]
fn reduce_motion_stills_grass_and_trees() {
    let still = wind_of(weather(1.0, 1.0), None, true);
    assert_eq!((still.grass, still.trees), (0.0, 0.0));
    let forced = wind_of(weather(1.0, 1.0), Some(1.0), true);
    assert_eq!(
        forced.grass, 1.0,
        "the debug API's strength wins, for screenshots"
    );
}

#[test]
fn a_forced_strength_wins_and_is_kept_in_range() {
    assert_eq!(wind_of(weather(1.0, 1.0), Some(0.2), false).grass, 0.2);
    assert_eq!(wind_of(None, Some(3.0), false).grass, 1.0);
}

#[test]
fn small_changes_leave_the_material_alone() {
    let wind = wind_of(weather(0.5, 0.2), None, false);
    let nudged = super::Wind {
        grass: wind.grass + 0.001,
        ..wind
    };
    assert!(looks_like(wind, nudged));
    assert!(!looks_like(wind, wind_of(weather(1.0, 1.0), None, false)));
}

#[test]
fn parting_keeps_the_nearest_rounded() {
    let standing = (0..20)
        .map(|i| Standing {
            at: Vec2::new(i as f32 * 10.0 + 0.1, 0.0),
            radius_units: 80,
        })
        .rev()
        .collect();
    let kept = parting(standing, Vec2::ZERO);
    assert_eq!(kept.len(), MOST_PARTING);
    assert_eq!(kept[0], Vec4::new(0.0, 0.0, 8.0, 0.0));
    assert_eq!(kept[MOST_PARTING - 1].x, 150.0);
}
