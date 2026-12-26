use super::*;

fn on_the_way(since: u64) -> Aloft {
    Aloft {
        moved: true,
        fighting: false,
        still_for: 0,
        since,
        can_land: true,
    }
}

#[test]
fn it_walks_a_while_and_then_flies() {
    assert_eq!(Flight::Landed.next_walking(on_the_way(0)), Flight::Landed);
    let rested = on_the_way(CALM_TICKS);
    assert_eq!(Flight::Landed.next_walking(rested), Flight::High);
    let chasing = Aloft {
        fighting: true,
        ..on_the_way(CHASING_TICKS)
    };
    assert_eq!(Flight::Landed.next_walking(chasing), Flight::High);
    // In a fight it needn't be moving to take off.
    let standing = Aloft {
        moved: false,
        ..chasing
    };
    assert_eq!(Flight::Landed.next_walking(standing), Flight::High);
}

#[test]
fn in_a_fight_it_goes_high_and_then_dives() {
    let up = |since| Aloft {
        fighting: true,
        ..on_the_way(since)
    };
    assert_eq!(Flight::High.next_walking(up(1)), Flight::High);
    assert_eq!(Flight::High.next_walking(up(HIGH_TICKS)), Flight::Low);
    assert_eq!(Flight::Low.next_walking(up(UP_TICKS - 1)), Flight::Low);
}

#[test]
fn it_comes_down_after_a_few_seconds_even_in_a_fight() {
    for fighting in [false, true] {
        let up = Aloft {
            fighting,
            ..on_the_way(UP_TICKS)
        };
        assert_eq!(Flight::High.next_walking(up), Flight::Landed);
        assert_eq!(Flight::Low.next_walking(up), Flight::Landed);
    }
}

#[test]
fn standing_still_it_stays_down() {
    let still = Aloft {
        moved: false,
        ..on_the_way(CALM_TICKS * 10)
    };
    assert_eq!(Flight::Landed.next_walking(still), Flight::Landed);
}

#[test]
fn over_water_it_stays_up() {
    let over = Aloft {
        can_land: false,
        ..on_the_way(UP_TICKS * 10)
    };
    assert_eq!(Flight::High.next_walking(over), Flight::High);
    assert_eq!(Flight::Landed.next_walking(over), Flight::High);
}
