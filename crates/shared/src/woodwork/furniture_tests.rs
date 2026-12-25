//! Making furniture (woodwork plan PR 6): the design and size kept when the
//! Chisel and Saw decide them, the wood always the parts'.

use super::*;
use crate::cask::Toast;
use crate::craft::Draft;
use crate::creature::CreatureKind;
use crate::furniture::{Barrel, Furniture, TableStyle};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;

fn piece(blank: Blank) -> Item {
    let cut = WoodCut {
        blank,
        green_day: None,
    };
    let id = Id::for_test(9);
    new_wood_piece(Material::Pine, cut, 60_000, Quality::Common, id, None)
}

fn steps(tools: &[Tool]) -> Vec<WoodStep> {
    let quality = |tool: Tool| (tool != Tool::Lathe).then_some(Quality::Common);
    (tools.iter())
        .map(|&tool| WoodStep {
            tool,
            quality: quality(tool),
        })
        .collect()
}

/// What a draft of `kind` asking `request` makes with `tools`, of pine.
fn made(kind: ItemKind, request: RollRequest, tools: &[Tool]) -> Item {
    let product = Product::of(kind).unwrap();
    let draft = Draft::new(kind, None, request);
    let row = steps(tools);
    let parts: Vec<Item> = product.parts.iter().map(|&b| piece(b)).collect();
    let parts: Vec<&Item> = parts.iter().collect();
    let making = Making {
        draft: &draft,
        steps: &row,
        parts: &parts,
        metal: &[],
        finish: None,
        toast: Toast::Untoasted,
        place: Place {
            workbench: true,
            fire: true,
        },
        today: 0,
        wearer: CreatureKind::Human,
    };
    let product = making.check().unwrap();
    let work_piece = Id::for_test(50);
    let uses = part_uses(&making, product, work_piece).unwrap();
    let history = plan_making(&making, product, &Default::default()).history;
    let (wearer, mut ids) = (CreatureKind::Human, stand_ins());
    let made = make(
        &making,
        product,
        &uses,
        history,
        Quality::Common,
        wearer,
        work_piece,
        None,
        &mut ids,
    );
    made.unwrap().item
}

fn form(item: &Item) -> crate::furniture::FurnitureForm {
    match &item.form {
        Some(ItemForm::Furniture(form)) => *form,
        _ => panic!("no furniture form"),
    }
}

const PEDESTAL: Furniture = Furniture::Table {
    style: TableStyle::Pedestal,
};

#[test]
fn every_furniture_kind_is_a_product() {
    for kind in crate::furniture::FURNITURE_KINDS {
        assert!(Product::of(kind).is_some(), "{kind:?}");
    }
}

#[test]
fn a_table_keeps_its_design_and_size_in_its_parts_wood() {
    let request = RollRequest {
        furniture: Some(PEDESTAL),
        furniture_size: Some((2, 1)),
        ..RollRequest::NONE
    };
    let tools = Product::of(ItemKind::Table).unwrap().tools;
    let table = form(&made(ItemKind::Table, request, tools));
    assert_eq!((table.furniture, table.size), (PEDESTAL, (2, 1)));
    assert_eq!(table.wood, Material::Pine);
}

#[test]
fn the_mallet_decides_a_barrel_and_the_chisel_a_table() {
    let topped = Furniture::Barrel {
        barrel: Barrel::Topped,
    };
    let request = RollRequest {
        furniture: Some(topped),
        ..RollRequest::NONE
    };
    let tools = Product::of(ItemKind::StandingBarrel).unwrap().tools;
    let barrel = form(&made(ItemKind::StandingBarrel, request, tools));
    assert_eq!(barrel.furniture, topped);
    let used = [Tool::Saw, Tool::Mallet];
    let draft = Draft::new(
        ItemKind::Table,
        None,
        RollRequest {
            furniture: Some(PEDESTAL),
            furniture_size: Some((2, 1)),
            ..RollRequest::NONE
        },
    );
    let product = Product::of(ItemKind::Table).unwrap();
    let kept = request_for(&draft, product, &used);
    assert_eq!(kept.furniture, None, "no Chisel: its design rolled");
    assert_eq!(kept.furniture_size, Some((2, 1)));
}
