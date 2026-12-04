//! Garments' own options asked by a design (tailoring plan PR 3b).

use super::*;
use crate::clothing::{ClothingPiece, offers, roll, roll_to};
use crate::item::Quality;
use crate::rng::Seed;

#[test]
fn an_ask_holds_one_value_an_option_and_joins() {
    let ask = GarmentAsk::default()
        .with(GarmentOpt::Length, 2)
        .with(GarmentOpt::Length, 3);
    assert_eq!(ask.get(GarmentOpt::Length), Some(3));
    assert_eq!(ask.iter().count(), 1);
    let sewn = GarmentAsk::default().with(GarmentOpt::Closure, 1);
    let both = ask.joined(sewn);
    assert_eq!(both.get(GarmentOpt::Closure), Some(1));
    assert!(GarmentAsk::default().is_empty());
    assert!(GarmentOpt::Closure.sewn() && !GarmentOpt::Length.sewn());
}

#[test]
fn nothing_asked_rolls_as_before() {
    for piece in ClothingPiece::ALL {
        for seed in 0..20 {
            let plain = roll(&mut Seed::new(seed).rng(), piece, Quality::Rare);
            let asked = roll_to(
                &mut Seed::new(seed).rng(),
                piece,
                Quality::Rare,
                &GarmentAsk::default(),
            );
            assert_eq!(asked, Ok(plain));
        }
    }
}

#[test]
fn every_value_offered_can_be_asked_for() {
    for piece in ClothingPiece::ALL {
        for seed in 0..12 {
            let given = offers(
                &mut Seed::new(seed).rng(),
                piece,
                Quality::Legendary,
                &GarmentAsk::default(),
            );
            for (at, offer) in given.iter().enumerate() {
                let before = given[..at]
                    .iter()
                    .fold(GarmentAsk::default(), |ask, o| ask.with(o.opt, o.picked));
                for &(value, _) in &offer.values {
                    let ask = before.with(offer.opt, value);
                    let rng = &mut Seed::new(seed + 100).rng();
                    let form = roll_to(rng, piece, Quality::Legendary, &ask);
                    assert!(form.is_ok(), "{piece:?} {:?} {value}", offer.opt);
                    let again = offers(
                        &mut Seed::new(seed + 100).rng(),
                        piece,
                        Quality::Legendary,
                        &ask,
                    );
                    assert_eq!(again[at].picked, value, "{piece:?} {:?}", offer.opt);
                }
            }
        }
    }
}

#[test]
fn a_value_that_cant_come_up_names_its_option() {
    let ask = GarmentAsk::default().with(GarmentOpt::Length, 200);
    let rng = &mut Seed::new(1).rng();
    assert_eq!(
        roll_to(rng, ClothingPiece::Tunic, Quality::Common, &ask),
        Err(GarmentOpt::Length)
    );
    let ask = GarmentAsk::default().with(GarmentOpt::Crown, 0);
    let rng = &mut Seed::new(1).rng();
    assert_eq!(
        roll_to(rng, ClothingPiece::Tunic, Quality::Common, &ask),
        Err(GarmentOpt::Crown)
    );
}
