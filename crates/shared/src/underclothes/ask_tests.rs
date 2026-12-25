//! Underclothes' own options asked by a design (tailoring plan PR 3b).

use crate::clothing::{GarmentAsk, GarmentOpt};
use crate::item::Quality;
use crate::rng::Seed;
use crate::underclothes::{UnderPiece, offers, roll, roll_to};

#[test]
fn nothing_asked_rolls_as_before() {
    for piece in UnderPiece::ALL {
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
    for piece in UnderPiece::ALL {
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
        roll_to(rng, UnderPiece::Shirt, Quality::Common, &ask),
        Err(GarmentOpt::Length)
    );
    let ask = GarmentAsk::default().with(GarmentOpt::Crown, 0);
    let rng = &mut Seed::new(1).rng();
    assert_eq!(
        roll_to(rng, UnderPiece::Shirt, Quality::Common, &ask),
        Err(GarmentOpt::Crown)
    );
}

#[test]
fn a_value_asked_is_never_another_one_whatever_was_picked_before() {
    let place = |piece, opt, name: &str| {
        (0..200).find_map(|seed| {
            let rng = &mut Seed::new(seed).rng();
            let given = offers(rng, piece, Quality::Legendary, &GarmentAsk::default());
            let offer = given.into_iter().find(|offer| offer.opt == opt)?;
            let at = offer.values.iter().find(|(_, value)| value == name)?.0;
            Some(at)
        })
    };
    for (piece, opt, name) in [
        (UnderPiece::Hose, GarmentOpt::Held, "Ties"),
        (UnderPiece::Hose, GarmentOpt::Held, "Garters"),
        (UnderPiece::Socks, GarmentOpt::Top, "Banded"),
        (UnderPiece::Socks, GarmentOpt::Top, "Hooks"),
    ] {
        let at = place(piece, opt, name).expect("it comes up");
        let ask = GarmentAsk::default().with(opt, at);
        for seed in 0..60 {
            if roll_to(&mut Seed::new(seed).rng(), piece, Quality::Legendary, &ask).is_err() {
                continue;
            }
            let rng = &mut Seed::new(seed).rng();
            let given = offers(rng, piece, Quality::Legendary, &ask);
            let offer = given.iter().find(|offer| offer.opt == opt).unwrap();
            let picked = offer.values.iter().find(|(at, _)| *at == offer.picked);
            assert_eq!(picked.unwrap().1, name, "{piece:?}, seed {seed}");
        }
    }
}
