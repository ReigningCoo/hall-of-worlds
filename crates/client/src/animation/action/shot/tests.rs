use shared::blade::Family as Blade;
use shared::combat::WeaponType;
use shared::creature::CreatureKind;

use super::*;
use crate::item_art::rig_for_tests;

fn body(kind: CreatureKind) -> Body {
    Body::of(&rig_for_tests(kind))
}

fn wield(side: Side, held: Held) -> Wield {
    Wield { side, held }
}

#[test]
fn every_family_has_its_way_and_its_hand() {
    let person = body(CreatureKind::Human);
    let shot = |family| shot_of(&[wield(Side::Left, Held::Ranged(family))], &person);
    assert_eq!(
        shot(Family::Bow),
        Some(Aimed {
            shot: Shot::Bow,
            side: Side::Left
        })
    );
    assert_eq!(shot(Family::Crossbow).map(|a| a.shot), Some(Shot::Crossbow));
    assert_eq!(shot(Family::Sling).map(|a| a.shot), Some(Shot::Whirl));
    assert_eq!(shot(Family::Lasso).map(|a| a.shot), Some(Shot::Whirl));
    assert_eq!(shot(Family::Boomerang).map(|a| a.shot), Some(Shot::Sidearm));
    assert_eq!(shot(Family::Net).map(|a| a.shot), Some(Shot::Net));
    assert_eq!(shot(Family::Blowgun).map(|a| a.shot), Some(Shot::Blowgun));
    assert_eq!(
        shot(Family::SpearThrower).map(|a| a.shot),
        Some(Shot::Overhand)
    );
}

#[test]
fn a_held_weapon_is_thrown_from_its_hand_and_a_dart_from_the_free_one() {
    let person = body(CreatureKind::Human);
    let javelin = Held::Weapon {
        weapon: WeaponType::Blade(Blade::Spear),
        two_handed: false,
    };
    let thrown = shot_of(&[wield(Side::Left, javelin)], &person).unwrap();
    assert_eq!((thrown.shot, thrown.side), (Shot::Overhand, Side::Left));
    let dart = shot_of(&[wield(Side::Right, Held::Shield)], &person).unwrap();
    assert_eq!(dart.side, Side::Left, "the hand without the shield");
}

#[test]
fn beasts_do_not_shoot() {
    assert_eq!(shot_of(&[], &body(CreatureKind::Wolf)), None);
}
