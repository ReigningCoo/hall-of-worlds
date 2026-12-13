use crate::entities::arena_view::Intention;

use super::*;

fn tally() -> Tally {
    Tally {
        tested: 2,
        alive: 1,
        seconds: 30.0,
        near: 100,
        bot_harm: 500,
        ..Tally::default()
    }
}

#[test]
fn a_fair_win_in_the_band_scores_best() {
    let good = challenge(Ended::BotsWon, &tally());
    let instant = challenge(
        Ended::BotsWon,
        &Tally {
            seconds: 2.0,
            ..tally()
        },
    );
    let untouched = challenge(
        Ended::BotsWon,
        &Tally {
            bot_harm: 0,
            ..tally()
        },
    );
    assert_eq!(good, 1000);
    assert!(instant < 300, "{instant}");
    assert!(untouched < good);
    assert!(challenge(Ended::MobsWon, &tally()) < good);
    assert!(challenge(Ended::Timeout, &tally()) < challenge(Ended::MobsWon, &tally()));
}

#[test]
fn dithering_reads_badly() {
    let calm = readable(&Tally {
        switches: 6,
        ..tally()
    });
    let dithering = readable(&Tally {
        switches: 60,
        flip_flops: 20,
        ..tally()
    });
    assert_eq!(calm, 1000);
    assert!(dithering < 200, "{dithering}");
}

#[test]
fn holding_off_unhurt_costs_all_but_prey() {
    let kiting = Tally {
        held_off: 80,
        ..tally()
    };
    assert!(penalty(Brain::Warband, &kiting) > 0);
    assert_eq!(penalty(Brain::Prey, &kiting), 0);
}

#[test]
fn doing_one_thing_all_bout_costs() {
    let same = Tally {
        doing: vec![(Intention::Charge, 100)],
        ..tally()
    };
    let mixed = Tally {
        doing: vec![(Intention::Charge, 60), (Intention::Retreat, 40)],
        ..tally()
    };
    assert!(penalty(Brain::Warband, &same) > penalty(Brain::Warband, &mixed));
}
