use shared::alchemy::{Apparatus, CERTAIN};

use super::bench::{Bench, Kind};
use super::limits::station_ok;
use super::markup::ALCHEMY;
use super::spaces::{MOST_HERBS, Place, places, put};
use super::words::chance_words;
use crate::craft_panel::{Input, swap};
use bevy::prelude::*;
use shared::id::Id;

#[test]
fn markup_is_good() {
    ALCHEMY.assert_good();
}

#[test]
fn steps_go_in_move_and_come_out() {
    let mut bench = Bench::default();
    bench.insert(0, Apparatus::Retort);
    bench.insert(0, Apparatus::Mortar);
    bench.insert(9, Apparatus::Retort);
    let order = |bench: &Bench| bench.steps.iter().map(|s| s.apparatus).collect::<Vec<_>>();
    use Apparatus::{Mortar, Retort};
    assert_eq!(order(&bench), [Mortar, Retort, Retort]);
    // The Mortar dragged to the end.
    bench.shift(0, 3);
    assert_eq!(order(&bench), [Retort, Retort, Mortar]);
    // And back before the first.
    bench.shift(2, 0);
    assert_eq!(order(&bench), [Mortar, Retort, Retort]);
    bench.remove(1);
    assert_eq!(order(&bench), [Mortar, Retort]);
}

/// An input counted as `kind`.
fn input(n: u64, kind: Kind) -> Option<Input<Kind>> {
    Some(Input {
        id: Id::stand_in(n),
        amount: 1,
        kind,
    })
}

#[test]
fn boxes_grow_as_they_fill_and_keep_to_limits() {
    let mut bench = Bench::default();
    bench.insert(0, Apparatus::Mortar);
    bench.insert(1, Apparatus::Retort);
    bench.insert(2, Apparatus::Cupel);
    assert_eq!(places(0, &bench.steps[0]), [Place::Input(0, 0)]);
    assert!(places(2, &bench.steps[2]).is_empty());
    for n in 0..MOST_HERBS {
        put(
            &mut bench,
            Place::Input(0, n),
            input(n as u64 + 1, Kind::Herb),
        );
    }
    // Room still for an oil.
    assert_eq!(places(0, &bench.steps[0]).len(), MOST_HERBS + 1);
    put(
        &mut bench,
        Place::Input(0, MOST_HERBS),
        input(90, Kind::Solvent),
    );
    assert_eq!(places(0, &bench.steps[0]).len(), MOST_HERBS + 1);
    assert_eq!(station_ok(&bench.steps[0]), Ok(()));
    // A ninth herb, a second oil or a herb twice is past a limit.
    let mut more = bench.steps[0].clone();
    more.inputs.set(99, input(50, Kind::Herb));
    assert!(station_ok(&more).unwrap_err().contains("at most 8"));
    let mut more = bench.steps[0].clone();
    more.inputs.set(0, input(91, Kind::Solvent));
    assert!(station_ok(&more).unwrap_err().contains("one oil"));
    let mut more = bench.steps[0].clone();
    more.inputs.set(0, input(2, Kind::Herb));
    assert!(station_ok(&more).unwrap_err().contains("already"));
    // Taking one out closes the gap.
    put(&mut bench, Place::Input(0, 0), None);
    assert_eq!(bench.steps[0].all(Kind::Herb)[0], Id::stand_in(2));
    // A liquid may be listed twice: two 100 ml from one stack; the solid
    // put first still goes to its own field.
    put(&mut bench, Place::Input(1, 0), input(60, Kind::Solid));
    put(&mut bench, Place::Input(1, 1), input(50, Kind::Liquid));
    put(&mut bench, Place::Input(1, 2), input(50, Kind::Liquid));
    let order = bench.order(1, None);
    let shared::alchemy::OrderStep::Retort { liquids, solid } = &order.steps[1] else {
        panic!("a Retort");
    };
    assert_eq!(liquids, &[Id::stand_in(50), Id::stand_in(50)]);
    assert_eq!(solid, &Some(Id::stand_in(60)));
    let shared::alchemy::OrderStep::Mortar { solvent, herbs } = &order.steps[0] else {
        panic!("a Mortar");
    };
    assert_eq!(solvent, &Some(Id::stand_in(90)));
    assert_eq!(herbs.len(), MOST_HERBS - 1);
}

#[test]
fn boxes_swap_between_steps() {
    let mut bench = Bench::default();
    bench.insert(0, Apparatus::Retort);
    bench.insert(1, Apparatus::Retort);
    put(&mut bench, Place::Input(0, 0), input(1, Kind::Liquid));
    put(&mut bench, Place::Input(1, 0), input(2, Kind::Liquid));
    let a = bench.steps[0].inputs.get(0).unwrap();
    let b = bench.steps[1].inputs.get(0);
    swap(
        &mut bench.steps,
        |s| &mut s.inputs,
        ((0, 0), (1, 0)),
        (a, b),
    );
    assert_eq!(bench.steps[0].all(Kind::Liquid), [Id::stand_in(2)]);
    assert_eq!(bench.steps[1].all(Kind::Liquid), [Id::stand_in(1)]);
    // Into the empty box after: it moves, leaving the first step empty.
    let a = bench.steps[0].inputs.get(0).unwrap();
    swap(
        &mut bench.steps,
        |s| &mut s.inputs,
        ((0, 0), (1, 1)),
        (a, None),
    );
    assert!(bench.steps[0].inputs.0.is_empty());
    assert_eq!(
        bench.steps[1].all(Kind::Liquid),
        [Id::stand_in(1), Id::stand_in(2)]
    );
}

#[test]
fn chance_in_words() {
    assert_eq!(chance_words(CERTAIN), "Chance 100%");
    assert_eq!(chance_words(CERTAIN / 8), "Chance 12.5%");
    // Skill past certain is certain.
    assert_eq!(chance_words(CERTAIN * 3 / 2), "Chance 100%");
}

#[test]
fn clear_takes_every_step_and_the_source_out() {
    let mut bench = Bench::default();
    bench.insert(0, Apparatus::Retort);
    bench.insert(1, Apparatus::Cupel);
    bench.source = Some(Id::stand_in(7));
    bench.clear();
    assert!(bench.steps.is_empty());
    assert_eq!(bench.source, None);
}

#[test]
fn an_apparatus_not_known_is_locked_and_says_how_to_learn_it() {
    let lang = shared::lang::Lang::new(shared::lang::Language::English);
    let look = super::boxes::locked_look(Apparatus::Alembic, &lang);
    assert!(look.locked);
    assert!(look.tip.contains("carry one to learn"), "{}", look.tip);
    assert!(look.tip.contains("distils"), "{}", look.tip);
}

#[test]
fn every_apparatus_says_what_it_does() {
    let lang = shared::lang::Lang::new(shared::lang::Language::English);
    for apparatus in Apparatus::ALL {
        let id = super::boxes::does_id(apparatus);
        assert!(lang.render(id, &shared::lang::Args::new()).is_ok(), "{id}");
    }
}

#[test]
fn the_source_goes_with_the_last_step() {
    let mut bench = Bench::default();
    bench.insert(0, Apparatus::Retort);
    bench.insert(1, Apparatus::Cupel);
    bench.source = Some(Id::stand_in(7));
    bench.remove(0);
    assert_eq!(bench.source, Some(Id::stand_in(7)));
    bench.remove(0);
    assert_eq!(bench.source, None);
}

#[test]
fn the_side_drops_below_a_wide_process() {
    use super::fit::process_width;
    assert!(process_width(5) <= 480.0);
    assert!(process_width(6) > 480.0);
}
