use shared::companion::{CompanionKind, Script, Stance, Trick};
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
    minded(CompanionKind::Hireling, stance, |mob, me| {
        mob.companion.as_mut().expect("tied").script = script;
        mob.doing = going(me, far);
    })
}

/// Going after the wolf, seen `far` cells west of its owner at `me`.
fn going(me: (i64, i64), far: i64) -> Doing {
    Doing::Going {
        after: wolf(),
        last_seen: (me.0 - far, me.1),
        gap: ATTACK_GAP,
    }
}

/// A companion after the wolf, `set` as wanted given where its owner beside
/// it is, once it has minded following them.
fn minded(kind: CompanionKind, stance: Stance, set: impl Fn(&mut Mob, (i64, i64))) -> Mob {
    let test = beside_a_mob(CreatureKind::Human, 3);
    let (owner, me) = (test.client.entity_id(), player(&test));
    let mut mob = the_mob(&test);
    mob.companion = Some(Tie::new(owner, kind, "Tom".into(), stance));
    mob.target = Some(wolf());
    set(&mut mob, me);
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

/// Whether a pet in this `stance` is still after a wolf `far` cells from its
/// owner.
fn pet_still_after(stance: Stance, far: i64) -> bool {
    let pet = minded(CompanionKind::Pet, stance, |mob, me| {
        mob.doing = going(me, far);
    });
    pet.target == Some(wolf())
}

#[test]
fn a_pet_following_goes_as_far_as_a_hireling_does() {
    for stance in [Stance::Follow, Stance::GuardMe] {
        assert!(pet_still_after(stance, FOLLOW_LEASH + SLACK));
        assert!(!pet_still_after(stance, FOLLOW_LEASH + SLACK + 1));
    }
    assert!(pet_still_after(Stance::Free, 40));
}

#[test]
fn a_pet_on_a_scent_gives_up_once_it_is_too_far_off_itself() {
    let tracking = |far: i64| {
        minded(CompanionKind::Pet, Stance::Follow, |mob, me| {
            mob.position = (me.0 - far, me.1);
            mob.doing = Doing::Tracking {
                after: wolf(),
                gap: ATTACK_GAP,
                since: 0,
            };
        })
    };
    let near = tracking(FOLLOW_LEASH + SLACK);
    assert!(matches!(near.doing, Doing::Tracking { .. }));
    let far = tracking(FOLLOW_LEASH + SLACK + 1);
    assert_eq!(far.target, None);
    assert!(far.following_owner());
}

#[test]
fn a_pet_guarding_a_spot_has_no_leash() {
    let pet = minded(CompanionKind::Pet, Stance::Follow, |mob, me| {
        let tie = mob.companion.as_mut().expect("tied");
        tie.trick = Some(Trick::GuardSpot);
        tie.stay = Some(me);
        mob.doing = going(me, 40);
    });
    assert_eq!(pet.leash(), None);
    assert_eq!(pet.target, Some(wolf()));
}
