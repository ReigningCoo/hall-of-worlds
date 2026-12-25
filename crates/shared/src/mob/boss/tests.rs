use super::*;

#[test]
fn every_boss_is_stronger_and_each_tier_more_so() {
    let rolled = Attributes::all(100);
    let raised = |tier| boss_attributes(rolled, tier);
    assert_eq!(raised(Quality::Common), Attributes::all(104));
    assert_eq!(raised(Quality::Uncommon), Attributes::all(106));
    assert_eq!(raised(Quality::Legendary), Attributes::all(112));
}

#[test]
fn a_boss_has_half_as_much_health_again() {
    assert_eq!(BossRank::Silver.most_health(20_000), 30_000);
}

#[test]
fn a_spawn_made_a_boss_has_its_rank_and_attributes() {
    let mut spawn = Spawn {
        attributes: Attributes::all(50),
        ..Default::default()
    };
    assert_eq!(spawn.boss, None);
    spawn.make_boss(BossRank::Silver, Quality::Common);
    assert_eq!(spawn.boss, Some(BossRank::Silver));
    assert_eq!(spawn.attributes, Attributes::all(54));
}
