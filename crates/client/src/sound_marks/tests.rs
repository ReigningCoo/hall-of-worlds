use bevy::prelude::*;

use super::look::{arcs, left, strength};
use super::pins::pinned_at;
use crate::common::SoundMarkers;

#[test]
fn louder_shows_stronger_with_more_arcs_but_the_faintest_still_shows() {
    assert!(strength(0) > 0.0);
    assert!(strength(300) < strength(800));
    assert_eq!(strength(1000), 1.0);
    assert_eq!(strength(5000), 1.0);
    assert_eq!(arcs(200), 2);
    assert_eq!(arcs(800), 3);
}

#[test]
fn it_fades_over_a_second() {
    assert_eq!(left(0.0), 1.0);
    assert!((left(0.5) - 0.5).abs() < 1e-5);
    assert_eq!(left(2.0), 0.0);
}

#[test]
fn off_screen_sounds_are_pinned_at_the_edge_in_their_direction() {
    let screen = Vec2::new(800.0, 600.0);
    assert_eq!(pinned_at(Vec2::new(400.0, 300.0), screen, 10.0), None);
    let right = pinned_at(Vec2::new(2000.0, 300.0), screen, 10.0).unwrap();
    assert!((right - Vec2::new(790.0, 300.0)).length() < 0.01);
    let above_left = pinned_at(Vec2::new(-400.0, -300.0), screen, 10.0).unwrap();
    assert!(above_left.x >= 10.0 - 0.01 && above_left.y >= 10.0 - 0.01);
    assert!(above_left.x < 400.0 && above_left.y < 300.0);
}

#[test]
fn the_setting_decides_when_markers_show() {
    assert!(!SoundMarkers::Off.shown(true));
    assert!(!SoundMarkers::OnlySneaking.shown(false));
    assert!(SoundMarkers::OnlySneaking.shown(true));
    assert!(SoundMarkers::On.shown(false));
    assert_eq!(SoundMarkers::default(), SoundMarkers::On);
}
