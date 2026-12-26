use super::*;
use crate::armour::Construction;
use crate::bonus::Raised;
use crate::creature::CreatureKind;
use crate::durability::Condition;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::material::Material;
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::skill::Skills;

fn plate(condition: Condition) -> Item {
    let mut item = make_item(
        &ItemOrder::plain(ItemKind::TorsoArmour, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(3),
        None,
        &mut || Id::for_test(2),
    );
    let Some(ItemForm::Torso(form)) = item.form.as_mut() else {
        panic!("torso armour has a torso form");
    };
    form.construction = Construction::Plate;
    form.material = Material::Steel;
    form.back = true;
    item.condition = condition;
    item
}

fn sword(working: u16) -> Weapon {
    Weapon {
        family: Some(WeaponType::Blade(crate::blade::Family::Sword)),
        grams: 1200,
        length_mm: 1000,
        split: Split::new(600, 300, 100),
        wear: WeaponWear {
            hardness: 100,
            working,
            armour: 1000,
        },
        ..Weapon::UNARMED
    }
}

fn fighter<'a>(attributes: &'a Attributes, skills: &'a Skills, worn: &'a [Item]) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: sword(1000),
            off: None,
            shield: None,
            slung: None,
        },
        guard: Guard::NONE,
        worn,
    }
}

#[test]
fn a_worn_weapon_hits_softer_and_a_broken_one_not_at_all() {
    let at = |working| blow(&sword(working), 100, 1000);
    assert!(at(750) < at(1000));
    assert_eq!(at(0), 0);
}

#[test]
fn a_hit_names_the_armour_it_met_and_how_hard_it_was() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    let worn = [plate(Condition::PERFECT)];
    let armoured = fighter(&attributes, &skills, &worn);
    let attacker = fighter(&attributes, &skills, &[]);
    let swing = attacker.swing(0);
    let mut met_plate = 0;
    for seed in 0..200 {
        let hit = attacker.harm(&swing, &armoured, None, &mut Seed::new(seed).rng());
        if let Some(layer) = hit.met.pieces().next() {
            assert_eq!(layer.item, Id::for_test(1));
            assert!(layer.taken > 0);
            assert_eq!(hit.met.hardest, 100, "steel");
            met_plate += 1;
        }
        assert_eq!(hit.met.shield, None);
    }
    assert!(met_plate > 0, "some blows land on the plate");
}

#[test]
fn worn_plate_keeps_less_off_and_broken_plate_nothing() {
    let attributes = Attributes::all(100);
    let skills = Skills::default();
    let total = |condition| {
        let worn = [plate(condition)];
        let armoured = fighter(&attributes, &skills, &worn);
        let attacker = fighter(&attributes, &skills, &[]);
        let swing = attacker.swing(0);
        (0..300)
            .map(|seed| {
                let hit = attacker.harm(&swing, &armoured, None, &mut Seed::new(seed).rng());
                u64::from(hit.harm.0)
            })
            .sum::<u64>()
    };
    let whole = total(Condition::PERFECT);
    let worn = total(Condition::new(3_000, 10_000));
    let broken = total(Condition::new(0, 10_000));
    let bare = {
        let armoured = fighter(&attributes, &skills, &[]);
        let attacker = fighter(&attributes, &skills, &[]);
        let swing = attacker.swing(0);
        (0..300)
            .map(|seed| {
                let hit = attacker.harm(&swing, &armoured, None, &mut Seed::new(seed).rng());
                u64::from(hit.harm.0)
            })
            .sum::<u64>()
    };
    assert!(whole < worn && worn < broken, "{whole} {worn} {broken}");
    assert_eq!(broken, bare);
}

#[test]
fn a_split_names_its_main_type() {
    assert_eq!(Split::new(600, 300, 100).main(), DamageType::Cut);
    assert_eq!(Split::new(0, 1000, 0).main(), DamageType::Stab);
    assert_eq!(Split::BLUNT.main(), DamageType::Blunt);
}
