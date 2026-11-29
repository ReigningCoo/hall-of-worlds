use shared::butchery::Taking;
use shared::item::Quality;

use super::colours::colour_of;
use super::lying::lying_of;
use super::panel::weight;
use crate::common::quality_colour;

#[test]
fn a_model_lies_on_the_ground_over_its_place() {
    // 400 mm tall, from 100 mm to its right to 60 mm to its left.
    let points = [[-100.0, 0.0, 0.0], [60.0, 400.0, 0.0], [0.0, 200.0, 50.0]];
    let lying = lying_of(points.into_iter(), 10.0).expect("points");
    assert_eq!(lying.lift, 90.0);
    assert_eq!(lying.shift, 200.0);
    assert_eq!(lying.thick, 160.0);
    assert!(lying_of(std::iter::empty(), 0.0).is_none());
}

#[test]
fn weights_read_in_grams_or_kilograms() {
    assert_eq!(weight(350), "350 g");
    assert_eq!(weight(4_850), "4.8 kg");
}

#[test]
fn parts_beyond_the_player_are_red_and_others_their_quality() {
    let rare = colour_of(Taking::At(Quality::Rare));
    assert_eq!(rare, quality_colour(Quality::Rare));
    assert_ne!(colour_of(Taking::Beyond), quality_colour(Quality::Poor));
}
