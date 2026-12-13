use shared::behaviour::{Caste, Family};
use shared::creature::{CreatureKind, Size};
use shared::mob::InHive;

use super::*;
use crate::entities::tests::{beside_a_mob, the_mob};

fn ant(caste: Caste) -> Mob {
    let mut mob = the_mob(&beside_a_mob(CreatureKind::GiantAnt, 4));
    mob.hive = Some(InHive {
        family: Family(1),
        caste,
        breed: 0,
        sting: false,
    });
    mob
}

#[test]
fn a_queen_keeps_to_her_chamber_and_the_rest_go_where_they_like() {
    let queen = ant(Caste::Queen);
    let home = queen.home;
    assert!(!leaves_chamber(&queen, (home.0 + CHAMBER, home.1)));
    assert!(leaves_chamber(&queen, (home.0 + CHAMBER + 1, home.1)));
    let worker = ant(Caste::Worker);
    assert!(!leaves_chamber(&worker, (home.0 + 20, home.1)));
}

#[test]
fn a_queen_is_bigger_than_her_workers() {
    assert_eq!(ant(Caste::Worker).size(), Size::Small);
    assert_eq!(ant(Caste::Queen).size(), Size::Medium);
}
