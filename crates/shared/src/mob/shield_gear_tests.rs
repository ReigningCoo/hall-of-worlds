use super::*;
use crate::id::Id;
use crate::material::Material;
use crate::shield::Family;

const PURPOSE: i64 = 7;

#[test]
fn goblins_and_orcs_sometimes_carry_a_shield_and_others_none() {
    for kind in [CreatureKind::Goblin, CreatureKind::Orc] {
        let carrying = (0..200)
            .filter(|&seed| {
                let roll = |what: i64| Seed::new(seed).at(&[PURPOSE, what]);
                roll_shield_gear(&roll, kind).is_some()
            })
            .count();
        assert!((50..130).contains(&carrying), "{kind:?}: {carrying}");
    }
    for kind in [
        CreatureKind::Kobold,
        CreatureKind::Giant,
        CreatureKind::Wolf,
    ] {
        let roll = |what: i64| Seed::new(1).at(&[PURPOSE, what]);
        assert!(roll_shield_gear(&roll, kind).is_none(), "{kind:?}");
    }
}

#[test]
fn a_shield_comes_last_in_a_mobs_gear_but_its_potions() {
    for seed in 0..100 {
        let roll = |what: i64| Seed::new(seed).at(&[PURPOSE, what]);
        let gear = super::super::gear::roll_gear(&roll, CreatureKind::Orc);
        let shields = gear.iter().filter(|(kind, _)| *kind == ItemKind::Shield);
        assert!(shields.count() <= 1);
        let potions = gear.iter().filter(|(kind, _)| *kind == ItemKind::Bottle);
        let last = gear.len() - 1 - potions.count();
        if let Some(at) = gear.iter().position(|(kind, _)| *kind == ItemKind::Shield) {
            assert_eq!(at, last);
        }
    }
}

#[test]
fn goblins_shields_are_hide_and_orcs_wooden_round_ones() {
    for n in 1..60 {
        for (kind, material) in [
            (CreatureKind::Goblin, Material::Rawhide),
            (CreatureKind::Orc, Material::Linden),
            (CreatureKind::ScorpionMan, Material::Bronze),
        ] {
            let mut item = Item::new(Id::stand_in(n), ItemKind::Shield);
            assert!(give_mob_shield(&mut item, kind));
            let Some(ItemForm::Shield(form)) = &item.form else {
                panic!("no shield form");
            };
            assert_eq!(form.family(), Family::Round);
            assert_eq!(form.main, material, "{kind:?}");
        }
    }
    let mut item = Item::new(Id::stand_in(1), ItemKind::Shield);
    assert!(!give_mob_shield(&mut item, CreatureKind::Kobold));
}
