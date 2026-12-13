use shared::creature::CreatureKind;

use super::*;

#[test]
fn nearer_scores_more() {
    assert_eq!(near_to(500, 500), 1000);
    assert_eq!(near_to(0, 1000), 0);
    assert!(near_to(400, 500) > near_to(200, 500));
}

#[test]
fn close_knit_races_keep_closer() {
    assert_eq!(spread_wanted(100), 10);
    assert!(spread_wanted(10) > spread_wanted(70));
}

#[test]
fn timid_prey_that_flees_is_true_to_its_nature() {
    let fleeing = Tally {
        near: 100,
        engaged: 0,
        hurt: 10,
        retreating: 10,
        ..Tally::default()
    };
    let fighting = Tally {
        near: 100,
        engaged: 90,
        hurt: 10,
        retreating: 0,
        ..Tally::default()
    };
    let reindeer = CreatureKind::Reindeer;
    assert!(nature(reindeer, &fleeing) > nature(reindeer, &fighting));
}
