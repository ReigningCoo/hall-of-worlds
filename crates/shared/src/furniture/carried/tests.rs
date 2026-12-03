use super::*;
use crate::door::Side;
use crate::furniture::{BenchStyle, ChairStyle, Furniture, TableStyle, Wood};
use crate::item::{Item, ItemKind};
use crate::item_form::{Field, ItemForm, Refused, RollRequest, fields, give_form_to};
use crate::material::Material;
use crate::rng::Seed;

fn id(n: u128) -> crate::id::Id {
    crate::id::Id::for_test(n)
}

/// Every design and size of every kind, as a form of oak.
fn every_form() -> Vec<(ItemKind, FurnitureForm)> {
    FURNITURE_KINDS
        .into_iter()
        .flat_map(|kind| {
            designs(kind).into_iter().flat_map(move |furniture| {
                sizes(furniture).into_iter().map(move |size| {
                    let form = FurnitureForm {
                        furniture,
                        size,
                        wood: Material::Oak,
                    };
                    (kind, form)
                })
            })
        })
        .collect()
}

#[test]
fn every_kind_is_furniture_and_has_designs() {
    for kind in FURNITURE_KINDS {
        assert!(kind.is_furniture(), "{kind:?}");
        assert!(!designs(kind).is_empty(), "{kind:?}");
        assert!(fields(kind).contains(&Field::Furniture), "{kind:?}");
    }
    let furniture = ItemKind::ALL.iter().filter(|kind| kind.is_furniture());
    assert_eq!(furniture.count(), FURNITURE_KINDS.len());
}

#[test]
fn every_design_is_wooden_and_carried_as_its_kind() {
    for (kind, form) in every_form() {
        assert!(!form.furniture.is_stone(), "{form:?}");
        assert_eq!(kind_of(form.furniture), Some(kind), "{form:?}");
        assert!(form.is_well_made(), "{form:?}");
    }
}

#[test]
fn every_form_puts_down_a_well_made_piece_some_way() {
    for (_, form) in every_form() {
        let made = [Side::North, Side::East, Side::South, Side::West]
            .into_iter()
            .any(|facing| form.piece((3, 4), facing).is_well_made());
        assert!(made, "{form:?}");
    }
}

#[test]
fn stone_pieces_and_sacks_are_not_carried() {
    let stone = Furniture::Table {
        style: TableStyle::StoneSlab,
    };
    assert_eq!(kind_of(stone), None);
    let sacks = Furniture::Sacks {
        sacks: crate::furniture::Sacks::One,
    };
    assert_eq!(kind_of(sacks), None);
    assert!(!designs(ItemKind::Chair).contains(&Furniture::Chair {
        style: ChairStyle::StoneBlock,
        arms: false,
    }));
}

#[test]
fn names_say_wood_design_and_size() {
    let table = FurnitureForm {
        furniture: Furniture::Table {
            style: TableStyle::Trestle,
        },
        size: (3, 2),
        wood: Material::Oak,
    };
    assert_eq!(table.name(), "Oak Trestle Table (3 × 2)");
    let chair = FurnitureForm {
        furniture: Furniture::Chair {
            style: ChairStyle::LadderBack,
            arms: true,
        },
        size: (1, 1),
        wood: Material::Walnut,
    };
    assert_eq!(chair.name(), "Walnut Ladder-back Chair with Arms");
    let settle = FurnitureForm {
        furniture: Furniture::Bench {
            style: BenchStyle::Settle,
        },
        size: (2, 1),
        wood: Material::Pine,
    };
    assert_eq!(settle.name(), "Pine Settle (2 × 1)");
}

#[test]
fn heavier_woods_weigh_more_and_shapes_fit_a_ground_grid() {
    for (_, form) in every_form() {
        let ebony = FurnitureForm {
            wood: Material::Ebony,
            ..form
        };
        assert!(ebony.grams() > form.grams(), "{form:?}");
        let shape = form.shape();
        assert!(shape.width <= 8 && shape.height <= 8, "{form:?}");
    }
}

#[test]
fn model_woods_are_themselves_and_others_nearest() {
    for wood in Wood::ALL {
        assert_eq!(Wood::nearest(wood.material()), wood);
    }
    // A pale wood is drawn pale, a dark one dark.
    assert_ne!(Wood::nearest(Material::Maple), Wood::Ebony);
    assert_eq!(Wood::nearest(Material::Iron), Wood::Oak);
}

#[test]
fn rolls_keep_to_what_is_asked() {
    let pedestal = Furniture::Table {
        style: TableStyle::Pedestal,
    };
    let request = RollRequest {
        furniture: Some(pedestal),
        furniture_size: Some((2, 1)),
        material: Some(Material::Cherry),
        ..RollRequest::NONE
    };
    for n in 0..20 {
        let mut item = Item::new(id(n), ItemKind::Table);
        give_form_to(&mut item, None, Seed::new(n as u64), &request, &mut || {
            id(99)
        })
        .unwrap();
        let Some(ItemForm::Furniture(form)) = item.form else {
            panic!("no furniture form");
        };
        assert_eq!((form.furniture, form.size), (pedestal, (2, 1)));
        assert_eq!(form.wood, Material::Cherry);
        assert_eq!(item.name(), "Cherry Pedestal Table (2 × 1)");
    }
    let too_big = RollRequest {
        furniture: Some(pedestal),
        furniture_size: Some((3, 2)),
        ..RollRequest::NONE
    };
    let mut item = Item::new(id(1), ItemKind::Table);
    let refused = give_form_to(&mut item, None, Seed::new(1), &too_big, &mut || id(99));
    assert_eq!(refused, Err(Refused(Field::FurnitureSize)));
    let not_a_chair = RollRequest {
        furniture: Some(pedestal),
        ..RollRequest::NONE
    };
    let mut item = Item::new(id(1), ItemKind::Chair);
    let refused = give_form_to(&mut item, None, Seed::new(1), &not_a_chair, &mut || id(99));
    assert_eq!(refused, Err(Refused(Field::Furniture)));
}

#[test]
fn every_kind_rolls_a_well_made_item_of_its_real_weight() {
    for kind in FURNITURE_KINDS {
        for n in 0..10 {
            let mut item = Item::new(id(n), kind);
            let seed = Seed::new(n as u64 * 31);
            give_form_to(&mut item, None, seed, &RollRequest::NONE, &mut || id(99)).unwrap();
            let Some(ItemForm::Furniture(form)) = &item.form else {
                panic!("{kind:?} has no furniture form");
            };
            assert!(form.is_well_made(), "{form:?}");
            assert_eq!(item.own_weight(), form.grams());
            assert_eq!(item.shape(), form.shape());
        }
    }
}
