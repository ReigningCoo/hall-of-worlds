use shared::creature::CreatureKind;
use shared::id::Id;
use shared::livestock::{LIFE_CYCLES, Stage, stages_of};

use super::furthest;

#[test]
fn a_pet_grows_up_and_never_grows_young_again() {
    let calf = (CreatureKind::Cattle, Id::for_test(5));
    let cycle = stages_of(calf.0).unwrap().juvenile_until * LIFE_CYCLES;
    let mut reached = None;
    let mut seen = Vec::new();
    // Two whole lives of a wild one, an hour at a time.
    for hour in 0..u64::from(cycle) * 2 {
        let now = furthest(reached, calf, hour * 60);
        assert!(reached.is_none_or(|before| before <= now));
        if reached != Some(now) {
            seen.push(now);
        }
        reached = Some(now);
    }
    assert_eq!(seen.last(), Some(&Stage::Adult));
    assert_eq!(furthest(Some(Stage::Adult), calf, 0), Stage::Adult);
}
