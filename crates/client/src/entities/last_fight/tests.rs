use shared::ability::Ability;
use shared::combat::HarmKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::Points;

use super::is_attack;

/// A companion, an enemy and two strangers.
const PET: u128 = 1;
const ENEMY: u128 = 2;
const DEER: u128 = 3;
const WOLF: u128 = 4;

fn attack(message: &ServerMessage) -> bool {
    is_attack(message, &|id| id == Id::for_test(PET), &|id| {
        id == Id::for_test(ENEMY)
    })
}

fn started(who: Option<u128>, ability: Ability, target: Option<u128>) -> bool {
    attack(&ServerMessage::AbilityStarted {
        who: who.map(Id::for_test),
        ability,
        target: target.map(Id::for_test),
        lands_in: 10,
        ready_in: 20,
    })
}

fn harmed(who: u128, kind: HarmKind) -> bool {
    attack(&ServerMessage::Harmed {
        id: Id::for_test(who),
        harm: Points::whole(1),
        left: 900,
        struck: None,
        critical: false,
        kind,
    })
}

#[test]
fn blows_by_or_on_the_player_and_theirs_are_attacks() {
    assert!(started(None, Ability::Attack, Some(DEER)));
    assert!(started(Some(WOLF), Ability::Attack, None));
    assert!(started(Some(PET), Ability::Attack, Some(WOLF)));
    assert!(started(Some(WOLF), Ability::RangedAttack, Some(PET)));
}

#[test]
fn strangers_fighting_each_other_are_not_the_players_fight() {
    assert!(!started(Some(WOLF), Ability::Attack, Some(DEER)));
    assert!(!harmed(DEER, HarmKind::Blow));
}

#[test]
fn a_kick_at_a_door_and_a_friends_spell_are_no_attack() {
    assert!(!started(None, Ability::Kick, None));
    assert!(!started(Some(PET), Ability::Magic, None));
    assert!(!started(None, Ability::Defend, Some(ENEMY)));
    assert!(started(Some(ENEMY), Ability::Magic, None));
    assert!(started(None, Ability::Magic, Some(ENEMY)));
}

#[test]
fn harm_seen_counts_but_not_poison_working() {
    assert!(harmed(PET, HarmKind::Blow));
    assert!(harmed(PET, HarmKind::Magic));
    assert!(!harmed(PET, HarmKind::Poison));
    let hit = |kind| {
        attack(&ServerMessage::AbilityLanded {
            who: Some(Id::for_test(WOLF)),
            target: None,
            landed: Landed::Hit {
                harm: Points::whole(1),
                left: 900,
                struck: None,
                critical: false,
                kind,
            },
        })
    };
    assert!(hit(HarmKind::Blow));
    assert!(!hit(HarmKind::Bleed));
}
