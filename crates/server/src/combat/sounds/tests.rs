use shared::combat::{Swing, Weapon};
use shared::id::Id;

use super::*;
use crate::combat::Pending;

const AT: Spot = Spot::middle_of((3, 4));

fn winding_up(act: Act, lands_at: u64) -> Pending {
    Pending {
        target: Id::for_test(1),
        act,
        lands_at,
    }
}

fn punch() -> Act {
    Act::Strike(Swing {
        weapon: Weapon::UNARMED,
        off_hand: false,
        cost: 100,
        wind_up: 50,
    })
}

#[test]
fn each_wind_up_is_heard_once_as_it_begins() {
    let mut fight = Fight::default();
    assert_eq!(fight.begins(AT), None);
    let blow = Some(Noise::blow(AT, Weapon::UNARMED.loudness));
    fight.pending = Some(winding_up(punch(), 10));
    assert_eq!(fight.begins(AT), blow);
    assert_eq!(fight.begins(AT), None);
    // Put back by a shield's bash, it is the same blow.
    fight.put_off(5);
    assert_eq!(fight.pending.unwrap().lands_at, 15);
    assert_eq!(fight.begins(AT), None);
    // Nor when it is brought back on.
    fight.bring_on(3);
    assert_eq!(fight.pending.unwrap().lands_at, 12);
    assert_eq!(fight.begins(AT), None);
    // The next, straight after it, is another.
    fight.pending = Some(winding_up(punch(), 25));
    assert_eq!(fight.begins(AT), blow);
}

#[test]
fn one_begun_after_another_was_called_off_is_heard() {
    let mut fight = Fight::default();
    for _ in 0..2 {
        fight.pending = Some(winding_up(punch(), 10));
        assert!(fight.begins(AT).is_some());
        fight.pending = None;
        assert_eq!(fight.begins(AT), None);
    }
}

#[test]
fn hammering_is_work_and_cooking_is_quiet() {
    let work = Some(Noise::new(Source::Work, AT));
    assert_eq!(Act::Smith.noise(AT), work);
    let felling = Act::FellTree {
        at: (0, 0),
        ticks: 40,
    };
    assert_eq!(felling.noise(AT), work);
    for quiet in [Act::Cook, Act::Alchemy, Act::Tailor] {
        assert_eq!(quiet.noise(AT), None);
    }
    // Heard as they happen instead.
    assert_eq!(Act::Cast.noise(AT), None);
    assert_eq!(Act::Shoot(Id::for_test(2)).noise(AT), None);
}
