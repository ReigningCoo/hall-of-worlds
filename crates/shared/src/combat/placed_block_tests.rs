//! Shields set on the ground stopping shots (shields plan PR 8).

use super::*;
use crate::creature::{CreatureKind, Size};
use crate::facing::Heading;
use crate::rng::Seed;
use crate::shield::{Design, MOST_COVER, PlacedShield, roll_design};
use crate::spot::Spot;

/// A shield of this design standing at the origin, facing east.
fn placed(design: Design) -> (Spot, PlacedShield) {
    let mut rng = Seed::new(7).rng();
    let form = roll_design(&mut rng, design, Size::Medium, None).unwrap();
    let shield = PlacedShield {
        form,
        quality: None,
        size: Size::Medium,
        heading: Heading::EAST,
    };
    (Spot::new(0, 0), shield)
}

const HUMAN: (CreatureKind, Size) = (CreatureKind::Human, Size::Medium);

fn behind(at: Spot) -> (CreatureKind, Size, Spot) {
    (HUMAN.0, HUMAN.1, at)
}

#[test]
fn a_pavise_covers_most_and_a_buckler_little() {
    let pavise = placed(Design::Pavise).1.cover_for(HUMAN.0, HUMAN.1);
    let round = placed(Design::RoundShield).1.cover_for(HUMAN.0, HUMAN.1);
    let buckler = placed(Design::Buckler).1.cover_for(HUMAN.0, HUMAN.1);
    assert_eq!(pavise, MOST_COVER);
    assert!(
        round < pavise && buckler < round,
        "{buckler} {round} {pavise}"
    );
}

#[test]
fn only_shots_from_in_front_at_someone_just_behind() {
    let shields = [placed(Design::Pavise)];
    let pavise = shields[0].1.cover_for(HUMAN.0, HUMAN.1);
    let just_behind = Spot::new(-100, 0);
    let east = Spot::new(2400, 0);
    let west = Spot::new(-2400, 0);
    let chance = |at: Spot, from: Spot| placed_block_chance(&shields, behind(at), from).0;
    assert_eq!(chance(just_behind, east), pavise);
    // From behind them, or with them in front of it, or far behind it.
    assert_eq!(chance(just_behind, west), 0);
    assert_eq!(chance(Spot::new(100, 0), east), 0);
    assert_eq!(chance(Spot::new(-800, 0), east), 0);
    // A shot from well to one side passes by it.
    assert_eq!(chance(just_behind, Spot::new(100, 2400)), 0);
}

#[test]
fn a_shot_stopped_is_rolled_by_its_cover() {
    let shields = [placed(Design::Pavise)];
    let mut stopped = 0;
    for seed in 0..200 {
        let mut rng = Seed::new(seed).rng();
        let from = Spot::new(2400, 30);
        if placed_block(&shields, behind(Spot::new(-100, 0)), from, &mut rng).is_some() {
            stopped += 1;
        }
    }
    assert!(stopped > 170, "{stopped}");
}
