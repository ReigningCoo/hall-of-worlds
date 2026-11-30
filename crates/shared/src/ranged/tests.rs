use super::table::{Cells, row, rows};
use super::*;
use crate::creature::Size;
use crate::item::{Item, ItemKind, MAX_SHAPE_SIDE};
use crate::item_form::{ItemForm, give_form_from};
use crate::material::Material;
use crate::requirement::{Requirement, item_requirements};
use crate::rng::Seed;
use crate::sheet::Attribute;
use crate::wear::takes_one_place;

fn rolled(family: Family, n: u64) -> Vec<RangedForm> {
    (0..n)
        .map(|seed| {
            let mut rng = Seed::new(seed).rng();
            roll_ranged(&mut rng, family, Size::Medium, None).expect("anything will do")
        })
        .collect()
}

#[test]
fn every_design_has_one_row_and_its_generic_is_generic_and_of_its_family() {
    for design in designs() {
        assert_eq!(rows().filter(|row| row.design == design).count(), 1);
        let generic = design.generic();
        assert!(generic.is_generic(), "{design:?}");
        assert_eq!(generic.family(), design.family(), "{design:?}");
        let row = row(design);
        assert!(!row.mains.is_empty(), "{design:?}");
        assert!(
            row.length.0 <= row.length.1 && row.length.0 > 0,
            "{design:?}"
        );
        assert!(matches!(row.hands, 1 | 2));
        assert_eq!(!row.spannings.is_empty(), row.family == Family::Crossbow);
        assert_eq!(!row.profiles.is_empty(), row.family == Family::Bow);
    }
}

#[test]
fn every_family_is_an_item_kind_and_back() {
    for family in Family::ALL {
        assert_eq!(family.kind().ranged_family(), Some(family));
        assert!(family.kind().comes_in_sizes());
    }
}

#[test]
fn rolls_keep_to_their_rows() {
    for family in Family::ALL {
        for form in rolled(family, 300) {
            let row = row(form.design);
            assert_eq!(form.family(), family);
            assert!((row.length.0..=row.length.1).contains(&form.length));
            assert!(row.mains.iter().any(|&(main, _)| main == form.main));
            assert_eq!(form.second.is_some(), !row.seconds.is_empty());
            assert_eq!(form.draw > 0, family.draws(), "{form:?}");
            let shape = form.shape();
            assert!(shape.width <= MAX_SHAPE_SIDE && shape.height <= MAX_SHAPE_SIDE);
            assert!(form.grams() > 0, "{form:?}");
            assert_eq!(form.name(), form.design.name());
        }
    }
}

#[test]
fn every_rolled_design_turns_up() {
    for design in designs().filter(|&design| row(design).weight > 0) {
        let family = design.family();
        assert!(
            rolled(family, 4000)
                .iter()
                .any(|form| form.design == design),
            "{design:?}"
        );
    }
}

#[test]
fn weights_are_near_the_research() {
    let longbow = RangedForm {
        design: Design::EnglishLongbow,
        length: 1980,
        draw: 70,
        main: Material::Yew,
        second: Some(Material::Hemp),
        profile: Some(Profile::Straight),
        spanning: None,
        count: 0,
        generic_only: false,
    };
    assert!(
        (600..1100).contains(&longbow.grams()),
        "{}",
        longbow.grams()
    );
    let steel = RangedForm {
        design: Design::SteelBow,
        length: 980,
        main: Material::Steel,
        ..longbow
    };
    assert!((700..1100).contains(&steel.grams()), "{}", steel.grams());
    let turkish = RangedForm {
        design: Design::TurkishBow,
        length: 1100,
        draw: 45,
        main: Material::Horn,
        ..longbow
    };
    assert!(turkish.grams() < 600, "{}", turkish.grams());
    for form in rolled(Family::Crossbow, 300) {
        assert!(
            (700..9000).contains(&form.grams()),
            "{form:?} {}",
            form.grams()
        );
    }
}

#[test]
fn metal_bows_ask_much_more_strength_and_spanning_eases_crossbows() {
    let mut rng = Seed::new(3).rng();
    let yew = roll_design(&mut rng, Design::Longbow, Size::Medium, Some(Material::Yew)).unwrap();
    let steel = RangedForm {
        design: Design::SteelBow,
        main: Material::Steel,
        ..yew
    };
    let yew_asks = yew.strength_asked(Size::Medium).unwrap();
    let steel_asks = steel.strength_asked(Size::Medium).unwrap();
    assert_eq!(
        u32::from(steel_asks),
        u32::from(yew_asks) * STRENGTH_METAL_PERCENT / 100
    );
    let windlass = RangedForm {
        design: Design::Arbalest,
        draw: 300,
        main: Material::Steel,
        spanning: Some(Spanning::Windlass),
        profile: None,
        ..yew
    };
    assert!(windlass.strength_asked(Size::Medium).unwrap() < 150);
    for form in rolled(Family::Sling, 20) {
        assert_eq!(form.strength_asked(Size::Medium), None);
    }
}

#[test]
fn scaled_ones_take_their_generic_names() {
    let mut rng = Seed::new(1).rng();
    let form = roll_design(&mut rng, Design::EnglishLongbow, Size::Large, None).unwrap();
    assert_eq!(form.name(), "Longbow");
    assert!(form.grams_at(Size::Large) > form.grams());
    assert!(form.draw_at(Size::Large) > form.draw);
}

#[test]
fn a_material_asked_for_is_kept_or_refused() {
    for seed in 0..50 {
        let mut rng = Seed::new(seed).rng();
        let steel = roll_ranged(&mut rng, Family::Bow, Size::Medium, Some(Material::Steel));
        let steel = steel.expect("steel bows exist");
        assert_eq!(
            (steel.design, steel.main),
            (Design::SteelBow, Material::Steel)
        );
    }
    let mut rng = Seed::new(0).rng();
    assert!(roll_ranged(&mut rng, Family::Bow, Size::Medium, Some(Material::Gold)).is_none());
    assert!(main_materials(Family::Bow).contains(&Material::Yew));
}

#[test]
fn every_skill_path_is_in_the_tree() {
    for family in Family::ALL {
        for form in rolled(family, 200) {
            assert!(form.skill().is_some(), "{}", form.skill_path());
        }
    }
    for path in [
        "combat/ranged/thrown/knife",
        "combat/ranged/thrown/axe",
        "combat/ranged/thrown/javelin",
    ] {
        assert!(crate::skill::SkillId::find(path).is_some(), "{path}");
    }
}

#[test]
fn a_bow_item_is_held_in_both_hands_and_asks_strength() {
    let mut item = Item::new(crate::id::Id::for_test(7), ItemKind::Bow);
    give_form_from(&mut item, None, Seed::new(5), &mut || {
        unreachable!("a bow holds nothing")
    });
    let Some(ItemForm::Ranged(form)) = &item.form else {
        panic!("a bow has a ranged form");
    };
    assert_eq!(form.hands(), 2);
    assert!(!takes_one_place(&item));
    let asked = item_requirements(&item);
    assert!(matches!(
        asked.as_slice(),
        [Requirement::Attribute {
            attribute: Attribute::Strength,
            ..
        }]
    ));
    assert_eq!(item.total_weight(), form.grams());
}

#[test]
fn shapes_follow_their_cells() {
    for design in designs() {
        if let Cells::Fixed(shape) = row(design).cells {
            let mut rng = Seed::new(2).rng();
            let form = roll_design(&mut rng, design, Size::Medium, None).unwrap();
            assert_eq!(form.shape(), shape);
        }
    }
}
