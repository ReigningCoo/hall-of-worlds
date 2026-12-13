use shared::id::Id;

use super::super::{ATTACK_GAP, Doing, FRIENDLY_GAP};
use super::cadence::{IN_FIGHT, Tier, span, wait};
use super::glance::{Glance, band};
use super::pick::pick;
use super::{Category, Intention, Think, Wake};

fn glance(seen: u16, nearest: u8) -> Glance {
    let mut glance = Glance::default();
    (glance.seen, glance.nearest) = (seen, nearest);
    glance
}

fn going(gap: i64) -> Doing {
    Doing::Going {
        after: Id::for_test(1),
        last_seen: (0, 0),
        gap,
    }
}

#[test]
fn what_it_is_about_sets_its_tier() {
    let nobody = Glance::default();
    assert_eq!(Tier::of(&Doing::Idle, nobody), Tier::Calm);
    assert_eq!(Tier::of(&Doing::Idle, glance(1, 3)), Tier::Stalking);
    assert_eq!(Tier::of(&going(ATTACK_GAP), nobody), Tier::Fighting);
    assert_eq!(Tier::of(&going(FRIENDLY_GAP), nobody), Tier::Stalking);
    let fleeing = Doing::Fleeing {
        from: Id::for_test(1),
        struck: false,
    };
    assert_eq!(Tier::of(&fleeing, nobody), Tier::Fighting);
}

#[test]
fn waits_fall_within_their_spans_and_far_is_slower() {
    assert_eq!(span(Category::Caster, Tier::Fighting), (IN_FIGHT, IN_FIGHT));
    assert_eq!(span(Category::Prey, Tier::Calm), (100, 200));
    for roll in 0..500 {
        let fighting = wait(span(Category::Warband, Tier::Fighting), false, roll);
        assert!((10..=20).contains(&fighting));
        let grazing = wait(span(Category::Prey, Tier::Calm), false, roll);
        assert!((100..=200).contains(&grazing));
        assert_eq!(wait((10, 20), true, roll), wait((10, 20), false, roll) * 4);
    }
}

#[test]
fn someone_more_or_nearer_wakes_it_once() {
    let mut think = Think::default();
    think.thought(0, 100);
    assert!(!think.due(50));
    think.glanced(glance(1, band(8)));
    assert_eq!(think.woken, Some(Wake::Sensed));
    assert!(think.due(50));
    think.thought(50, 100);
    // The same again, or further off, wakes nothing; nearer does.
    think.glanced(glance(1, band(9)));
    assert!(!think.due(60));
    think.glanced(glance(1, band(2)));
    assert!(think.due(60));
    assert_eq!(think.why, Some(Wake::Sensed));
}

#[test]
fn the_first_reason_is_kept_and_its_timer_runs_out() {
    let mut think = Think::default();
    think.thought(0, 10);
    think.wake(Wake::Harmed);
    think.wake(Wake::Done);
    think.thought(5, 10);
    assert_eq!(think.why, Some(Wake::Harmed));
    assert!(!think.due(14));
    assert!(think.due(15));
}

#[test]
fn the_budget_takes_the_woken_then_the_longest_due() {
    let at = |next: u64| {
        let mut think = Think::default();
        think.thought(0, next);
        think
    };
    let mut woken = at(90);
    woken.wake(Wake::Harmed);
    let thinks = [at(5), at(50), woken, at(1), at(3)];
    let picked = pick(thinks.iter().enumerate(), 10, 3);
    assert_eq!(picked, vec![2, 3, 4]);
    // Those left over think next tick, the budget allowing.
    assert_eq!(pick(thinks.iter().enumerate(), 10, 5), vec![2, 3, 4, 0]);
}

#[test]
fn what_it_does_is_named_as_an_intention() {
    assert_eq!(
        Intention::of_doing(&going(ATTACK_GAP)),
        Some(Intention::Charge)
    );
    assert_eq!(
        Intention::of_doing(&going(FRIENDLY_GAP)),
        Some(Intention::Approach)
    );
    let home = Doing::GoingHome { since: 0 };
    assert_eq!(Intention::of_doing(&home), Some(Intention::Gather));
    assert_eq!(Intention::of_doing(&Doing::Idle), None);
    assert_eq!(Intention::KeepRange.name(), "Keep range");
}

#[test]
fn someone_out_of_reach_is_left_be_a_while() {
    let mut think = Think::default();
    let (deer, other) = (Id::for_test(5), Id::for_test(6));
    think.no_way_to(deer, 100);
    assert!(think.out_of_reach(deer, 100));
    assert!(think.out_of_reach(deer, 100 + super::out_of_reach::LEFT_FOR - 1));
    assert!(!think.out_of_reach(deer, 100 + super::out_of_reach::LEFT_FOR));
    assert!(!think.out_of_reach(other, 100));
}
