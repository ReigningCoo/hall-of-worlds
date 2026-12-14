//! Bandits and hedge mages (Bestiary plan PR 3): a placed band's own temper
//! makes humans hostile, while peaceful humans and centaurs leave a player
//! alone; a hedge mage casts.

use shared::behaviour::Band;
use shared::creature::{CreatureKind, Temper};
use shared::rng::Seed;
use shared::sheet::Feeling;

use super::choice::Choice;
use super::tests::{beside_a_mob, run, the_mob};
use super::think::Category;

/// A player three cells from a mob of `kind` in `band` (none: the band it had).
fn beside(kind: CreatureKind, band: Option<&str>) -> crate::connections::tests::TestClient {
    let mut test = beside_a_mob(kind, 3);
    let population = test.world.populations.0.values_mut().next().unwrap();
    if let Some(key) = band {
        population.mobs[0].band = Band::placed(Seed::new(7), key);
    }
    test
}

#[test]
fn bandits_attack_a_player() {
    let mut test = beside(CreatureKind::Human, Some("bandits"));
    let mob = the_mob(&test);
    assert_eq!(mob.temper(), Temper::Hostile);
    let me = test.client.entity_id();
    assert_eq!(mob.feeling(CreatureKind::Human, None), Feeling::Unfriendly);
    run(&mut test, 3);
    assert_eq!(the_mob(&test).scores.chosen, Some(Choice::Attack(me)));
}

#[test]
fn peaceful_humans_and_centaurs_leave_a_player_alone() {
    for kind in [CreatureKind::Human, CreatureKind::Centaur] {
        let mut test = beside(kind, None);
        assert_ne!(the_mob(&test).temper(), Temper::Hostile, "{kind:?}");
        run(&mut test, 10);
        let me = test.client.entity_id();
        let chosen = the_mob(&test).scores.chosen;
        assert_ne!(chosen, Some(Choice::Attack(me)), "{kind:?}");
    }
}

#[test]
fn hedge_mages_are_casters_and_outlaws_hostile() {
    let test = beside(CreatureKind::Human, Some("hedge_mages"));
    let mob = the_mob(&test);
    let behaviours = shared::behaviour::Behaviours::built_in();
    let def = behaviours.of(mob.kind);
    let grimoire = shared::grimoire::Grimoire::built_in();
    assert_eq!(Category::of(&mob, def, &grimoire), Category::Caster);
    let test = beside(CreatureKind::Elf, Some("outlaws"));
    assert_eq!(the_mob(&test).temper(), Temper::Hostile);
}
