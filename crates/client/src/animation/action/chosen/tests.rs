use shared::blade::Family as Blade;
use shared::blunt::Family as Blunt;

use super::*;
use crate::item_art::rig_for_tests;

fn acting(ability: Ability, nth: u32) -> Acting {
    Acting {
        ability,
        started: 0.0,
        lands: 0.5,
        ready: 1.0,
        nth,
        chained: false,
    }
}

fn body(kind: CreatureKind) -> Body {
    Body::of(&rig_for_tests(kind))
}

fn weapon(side: Side, weapon: WeaponType, two_handed: bool) -> Wield {
    Wield {
        side,
        held: Held::Weapon { weapon, two_handed },
    }
}

#[test]
fn points_thrust_edges_slash_and_heads_come_down() {
    let person = body(CreatureKind::Human);
    let with = |kind| {
        let held = [weapon(Side::Right, kind, false)];
        choose(&acting(Ability::Attack, 0), &held, &person, None).map(|c| c.moves)
    };
    assert_eq!(with(WeaponType::Blade(Blade::Dagger)), Some(Move::Thrust));
    assert_eq!(with(WeaponType::Blade(Blade::Sword)), Some(Move::Slash));
    assert_eq!(with(WeaponType::Blunt(Blunt::Mace)), Some(Move::Overhead));
}

#[test]
fn two_weapons_take_turns_and_a_two_handed_one_uses_both_hands() {
    let person = body(CreatureKind::Human);
    let held = [
        weapon(Side::Right, WeaponType::Blade(Blade::Sword), false),
        weapon(Side::Left, WeaponType::Blade(Blade::Dagger), false),
    ];
    let first = choose(&acting(Ability::Attack, 0), &held, &person, None).unwrap();
    let second = choose(&acting(Ability::Attack, 1), &held, &person, None).unwrap();
    assert_eq!((first.side, first.moves), (Side::Right, Move::Slash));
    assert_eq!((second.side, second.moves), (Side::Left, Move::Thrust));
    let great = [weapon(
        Side::Right,
        WeaponType::Blade(Blade::LongSword),
        true,
    )];
    assert!(
        choose(&acting(Ability::Attack, 0), &great, &person, None)
            .unwrap()
            .both
    );
}

#[test]
fn empty_hands_punch_in_turn_and_kick_with_a_leg() {
    let person = body(CreatureKind::Human);
    let first = choose(&acting(Ability::Attack, 0), &[], &person, None).unwrap();
    let second = choose(&acting(Ability::Attack, 1), &[], &person, None).unwrap();
    assert_eq!(first.moves, Move::Punch);
    assert_ne!(first.side, second.side);
    let kick = choose(&acting(Ability::Kick, 0), &[], &person, None).unwrap();
    assert_eq!(kick.moves, Move::Kick);
}

#[test]
fn beasts_bite_and_strike_with_their_own_weapons() {
    let horse = body(CreatureKind::Horse);
    let kind = Some(CreatureKind::Horse);
    let first = choose(&acting(Ability::Attack, 0), &[], &horse, kind).unwrap();
    let second = choose(&acting(Ability::Attack, 1), &[], &horse, kind).unwrap();
    assert_eq!((first.moves, second.moves), (Move::Bite, Move::Claw));
    let wolf = body(CreatureKind::Wolf);
    let bite = choose(
        &acting(Ability::Attack, 0),
        &[],
        &wolf,
        Some(CreatureKind::Wolf),
    );
    assert_eq!(bite.map(|c| c.moves), Some(Move::Bite));
}

#[test]
fn a_shield_is_raised_and_driven_on_its_own_side() {
    let person = body(CreatureKind::Human);
    let held = [Wield {
        side: Side::Right,
        held: Held::Shield,
    }];
    let guard = choose(&acting(Ability::Defend, 0), &held, &person, None).unwrap();
    assert_eq!((guard.moves, guard.side), (Move::Guard, Side::Right));
    let bash = choose(&acting(Ability::Bash, 0), &held, &person, None).unwrap();
    assert_eq!(bash.moves, Move::Bash);
    // Abilities with no move yet (casting, crafts) are left alone.
    assert_eq!(
        choose(&acting(Ability::Magic, 0), &held, &person, None),
        None
    );
}

#[test]
fn a_wyvern_bites_then_stings() {
    let kind = Some(CreatureKind::Wyvern);
    let wyvern = body(CreatureKind::Wyvern);
    let moves = [0, 1].map(|nth| choose(&acting(Ability::Attack, nth), &[], &wyvern, kind));
    let moves = moves.map(|chosen| chosen.unwrap().moves);
    assert_eq!(moves, [Move::Bite, Move::Sting]);
}
