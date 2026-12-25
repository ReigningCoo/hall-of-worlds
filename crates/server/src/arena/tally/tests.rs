use shared::creature::CreatureKind;
use shared::id::Id;

use super::*;

/// A wolf that never moves, with someone in its sights or not.
fn wolf(target: Option<Id>) -> MobView {
    MobView {
        id: Id::NOBODY,
        kind: CreatureKind::Wolf,
        band: 0,
        position: (4, 4),
        health: 1000,
        doing: None,
        acted: None,
        target,
        category: None,
        hive: None,
    }
}

fn at(tick: u64) -> Seen {
    Seen {
        tick,
        near: false,
        kin: None,
        bot_health: 1000,
    }
}

#[test]
fn a_rest_is_no_part_of_being_stuck() {
    let (mut tally, mut track) = (Tally::default(), Track::default());
    for tick in 0..STUCK * 2 {
        tally.see(&mut track, &wolf(None), at(tick));
    }
    let found = STUCK * 2;
    // Counted from the last tick it had no target.
    for tick in found..found + STUCK - 1 {
        tally.see(&mut track, &wolf(Some(Id::NOBODY)), at(tick));
    }
    assert_eq!(tally.stuck, 0);
    tally.see(&mut track, &wolf(Some(Id::NOBODY)), at(found + STUCK - 1));
    assert_eq!(tally.stuck, 1);
}
