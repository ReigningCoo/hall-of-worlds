use shared::companion::{CompanionKind, Script, Stance};
use shared::creature::CreatureKind;
use shared::id::Id;

use super::super::super::tests::{beside_a_mob, player, the_mob};
use super::super::super::{ATTACK_GAP, Doing, Mob, Spot};
use super::super::Tie;
use super::super::follow::mind_follow;
use super::{FOLLOW_LEASH, SLACK};

fn wolf() -> Id {
    Id::for_test(70)
}

/// What a hireling fighting by `script` in this `stance`, beside its owner,
/// does about a wolf it is after `far` cells from them.
fn after_a_wolf(script: Script, stance: Stance, far: i64) -> Mob {
    let test = beside_a_mob(CreatureKind::Human, 3);
    let (owner, me) = (test.client.entity_id(), player(&test));
    let mut mob = the_mob(&test);
    let mut tie = Tie::new(owner, CompanionKind::Hireling, "Tom".into(), stance);
    tie.script = script;
    mob.companion = Some(tie);
    mob.target = Some(wolf());
    mob.doing = Doing::Going {
        after: wolf(),
        last_seen: (me.0 - far, me.1),
        gap: ATTACK_GAP,
    };
    let spot = Spot {
        id: owner,
        character: None,
        kind: CreatureKind::Human,
        position: me,
        at: shared::spot::Spot::middle_of(me),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    };
    let population = test.world.populations.0.values().next().unwrap();
    mind_follow(&mut mob, &population.level, &[spot], 0);
    mob
}

#[test]
fn following_it_lets_an_enemy_that_gets_away_go() {
    let near = after_a_wolf(Script::Skirmisher, Stance::Follow, FOLLOW_LEASH + SLACK);
    assert_eq!(near.target, Some(wolf()));
    let far = after_a_wolf(Script::Skirmisher, Stance::Follow, FOLLOW_LEASH + SLACK + 1);
    assert_eq!(far.target, None);
    assert!(!matches!(far.doing, Doing::Going { after, .. } if after == wolf()));
}

#[test]
fn free_it_goes_as_far_as_its_script_lets_it() {
    let berserker = after_a_wolf(Script::Berserker, Stance::Free, 40);
    assert_eq!(berserker.target, Some(wolf()));
    let guardian = after_a_wolf(Script::Guardian, Stance::Free, 40);
    assert_eq!(guardian.target, None);
}

#[test]
fn one_that_shoots_goes_after_those_further_off() {
    let archer = after_a_wolf(Script::Archer, Stance::Follow, FOLLOW_LEASH * 2);
    assert_eq!(archer.target, Some(wolf()));
}
