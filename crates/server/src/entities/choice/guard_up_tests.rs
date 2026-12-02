use super::guard_up::{SHIELD_SCORE, WEAPON_SCORE, raises_guard};

#[test]
fn only_when_attacked_and_ready() {
    assert!(raises_guard(true, false, true, 0));
    assert!(!raises_guard(false, false, true, 0));
    assert!(!raises_guard(true, true, true, 0));
}

#[test]
fn a_shield_raises_it_more_often() {
    let raised = |shield| {
        (0..100)
            .filter(|&roll| raises_guard(true, false, shield, roll))
            .count()
    };
    assert_eq!(raised(true) as u64, SHIELD_SCORE);
    assert_eq!(raised(false) as u64, WEAPON_SCORE);
}

#[test]
fn a_mob_hurt_by_whom_it_fights_raises_its_guard_and_then_must_wait() {
    use shared::combat::{DEFEND_COST, recharging};
    use shared::creature::CreatureKind;

    use super::defend_turn;
    use crate::entities::tests::beside_a_mob;

    let mut test = beside_a_mob(CreatureKind::Orc, 1);
    let player = test.client.entity_id();
    let tick = test.world.action_clock.ticks();
    let population = test.world.populations.0.values_mut().next().unwrap();
    let mob = &mut population.mobs[0];
    // Never by someone who hasn't hurt it.
    let stranger = shared::id::Id::stand_in(9);
    assert!((tick..tick + 40).all(|t| defend_turn(mob, stranger, t).is_none()));
    mob.harmed_by.harmed(player, tick);
    let raised = (tick..tick + 40).find_map(|t| defend_turn(mob, player, t).map(|cost| (t, cost)));
    let (at, cost) = raised.expect("it raises its guard at some point");
    assert_eq!(cost, DEFEND_COST);
    assert!(mob.spells.guard().defence > 1000);
    assert!(recharging(mob.spells.effects(), at + 1));
    assert!(defend_turn(mob, player, at + 1).is_none());
}
