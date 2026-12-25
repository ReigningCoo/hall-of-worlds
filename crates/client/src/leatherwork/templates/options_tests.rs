//! Everything the Templates tab's extra dropdowns offer can be made of
//! leather, with every tool, and keeps the option.

use shared::craft::{Draft, WorkHistory};
use shared::creature::CreatureKind;
use shared::id::{Id, stand_ins};
use shared::item::{Item, ItemKind, Quality};
use shared::item_form::{Field, ItemOrder, try_make_item};
use shared::leatherwork;
use shared::material::Material;
use shared::rng::Seed;
use shared::stock::{Stock, StockForm, new_item};

use super::{Templates, kinds};
use crate::craft_panel::field_tests::{all_offered, drafts, keeps};

const HUMAN: CreatureKind = CreatureKind::Human;

fn leather_stock(stock: Stock, material: Material) -> Item {
    let form = StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams: 60_000,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(10), None)
}

fn metal_part(kind: ItemKind, count: u32, id: u128) -> Item {
    let order = ItemOrder::plain(kind, Quality::Common);
    let (id, new_id) = (Id::for_test(id), &mut stand_ins());
    let mut item = try_make_item(&order, HUMAN, id, Seed::new(1), None, new_id).unwrap();
    if item.is_counted() {
        item.count = count;
    }
    item
}

/// Made of `leather` with every one of Leatherwork's tools.
fn leatherworked(draft: &Draft, leather: Material) -> Option<Item> {
    let construction = draft.request.construction;
    let product = leatherwork::Product::of(draft.kind, construction)?;
    let steps = leatherwork::Tool::ALL.map(|tool| leatherwork::LeatherStep {
        tool,
        quality: Some(Quality::Common),
    });
    let hide = leather_stock(Stock::Leather, leather);
    let thread = leather_stock(Stock::Thread, Material::Linen);
    let mut metal: Vec<Item> = (0..product.buckles)
        .map(|n| metal_part(ItemKind::Buckle, 1, 20 + u128::from(n)))
        .collect();
    if product.riveted {
        metal.push(metal_part(ItemKind::Rivets, 5_000, 30));
    }
    let metal: Vec<&Item> = metal.iter().collect();
    let making = leatherwork::Making {
        draft,
        steps: &steps,
        leather: &[&hide],
        thread: product.sewn.then_some(&thread),
        metal: &metal,
        water: false,
        finish: None,
        bench: true,
        wearer: HUMAN,
    };
    let product = making.check().ok()?;
    let id = Id::for_test(50);
    let uses = leatherwork::part_uses(&making, product, id).ok()?;
    let history = WorkHistory::default();
    let new_id = &mut stand_ins();
    leatherwork::make(
        &making,
        product,
        &uses,
        history,
        Quality::Common,
        HUMAN,
        id,
        None,
        new_id,
    )
    .ok()
}

#[test]
fn every_option_templates_offer_can_be_made_of_leather() {
    let templates = Templates::default();
    let drafts = drafts(&templates.writer, &kinds());
    for (draft, field) in &drafts {
        let construction = draft.request.construction;
        let product = leatherwork::Product::of(draft.kind, construction).unwrap();
        let kept = leatherwork::request_for(draft, product, &leatherwork::Tool::ALL);
        keeps(draft, *field, &kept);
        let made = Stock::Leather
            .materials()
            .into_iter()
            .find_map(|leather| leatherworked(draft, leather));
        assert!(made.is_some(), "{draft:?}");
    }
    all_offered(
        &drafts,
        &[
            Field::Trap,
            Field::Build,
            Field::Height,
            Field::Toe,
            Field::Heel,
            Field::Fastening,
            Field::Decoration,
        ],
    );
}
