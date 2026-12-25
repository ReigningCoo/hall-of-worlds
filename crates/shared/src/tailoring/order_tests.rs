//! An order checked against what is carried and where (tailoring plan PR
//! 5): tools from a bench before carried ones, a town's, what is named
//! carried once, the Loom and Spinning Wheel, and the Vat's heat.

use super::tests::{dye_bottle, fibre, piece, stock};
use super::*;
use crate::clothing::Weave;
use crate::craft::Draft;
use crate::crafting_bench::{Craft, new_tool};
use crate::fibre::Fibre;
use crate::herb::Rgb;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::RollRequest;
use crate::material::Material;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm};

pub(super) fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn tool(kind: ItemKind, quality: Quality, id: u128) -> Item {
    new_tool(Id::for_test(id), kind, quality)
}

fn spin(inputs: Vec<Id>) -> TailoringOrder {
    TailoringOrder {
        steps: vec![Tool::Cards, Tool::Spindle],
        job: TailorJob::Process {
            inputs,
            combed: false,
            cloth: ClothAsk::default(),
            dyes: Vec::new(),
            water: None,
        },
        bench: None,
        count: 1,
    }
}

pub(super) fn tunic(dyes: Vec<(Id, u32)>) -> TailoringOrder {
    let mut steps = vec![Tool::Shears, Tool::Needle];
    if !dyes.is_empty() {
        steps.push(Tool::Vat);
    }
    TailoringOrder {
        steps,
        job: TailorJob::Make {
            fur: None,
            gold: None,
            draft: Draft::new(ItemKind::Tunic, None, RollRequest::NONE),
            cloth: vec![Id::for_test(3)],
            thread: Some(Id::for_test(4)),
            dyes,
            potion: None,
        },
        bench: None,
        count: 1,
    }
}

pub(super) fn wool_cloth() -> Item {
    let form = StockForm {
        weave: Some(Weave::Plain),
        ..stock(Stock::Cloth, Material::Wool, 5_000)
    };
    piece(form, 3)
}

pub(super) fn linen_thread() -> Item {
    piece(stock(Stock::Thread, Material::Linen, 200), 4)
}

#[test]
fn tools_come_from_the_bench_then_what_is_carried_then_the_town() {
    let carried = carrying(vec![tool(ItemKind::Spindle, Quality::Poor, 9)]);
    let on_bench = [tool(ItemKind::Spindle, Quality::Rare, 10)];
    let mut shop = Tailorshop {
        bench: Some(&on_bench),
        craft: Some(Craft::SpinningWheel),
        ..Tailorshop::default()
    };
    let quality = |shop: &Tailorshop, tool| carried.tailor_tool(tool, shop).map(|s| s.quality);
    assert_eq!(quality(&shop, Tool::Spindle), Some(Some(Quality::Rare)));
    shop.bench = None;
    shop.craft = None;
    assert_eq!(quality(&shop, Tool::Spindle), Some(Some(Quality::Poor)));
    assert_eq!(quality(&shop, Tool::Shears), None);
    shop.town = true;
    assert_eq!(quality(&shop, Tool::Shears), Some(Some(Quality::Common)));
}

#[test]
fn a_loom_or_wheel_is_its_own_common_tool_and_a_better_one_still_counts() {
    let at = |craft| Tailorshop {
        craft: Some(craft),
        bench: Some(&[]),
        ..Tailorshop::default()
    };
    let (loom, wheel) = (at(Craft::Loom), at(Craft::SpinningWheel));
    let step = |carried: &Inventory, tool, shop: &Tailorshop| {
        let step = carried.tailor_tool(tool, shop)?;
        Some((step.quality.unwrap(), shop.wears_tool(&step)))
    };
    let common = Some((Quality::Common, false));
    let empty = carrying(Vec::new());
    assert_eq!(step(&empty, Tool::BandLoom, &loom), common);
    assert_eq!(step(&empty, Tool::Spindle, &wheel), common);
    assert_eq!(step(&empty, Tool::Spindle, &loom), None);
    assert_eq!(step(&empty, Tool::BandLoom, &wheel), None);
    assert_eq!(step(&empty, Tool::Shears, &loom), None);
    let with = |quality| carrying(vec![tool(ItemKind::Spindle, quality, 9)]);
    assert_eq!(step(&with(Quality::Poor), Tool::Spindle, &wheel), common);
    assert_eq!(
        step(&with(Quality::Rare), Tool::Spindle, &wheel),
        Some((Quality::Rare, true))
    );
    assert_eq!(
        step(&with(Quality::Common), Tool::Spindle, &loom),
        Some((Quality::Common, true)),
        "worn away from a wheel"
    );
}

#[test]
fn looms_and_wheels_are_the_benches_or_a_towns() {
    let at = |craft| Tailorshop {
        craft: Some(craft),
        bench: Some(&[]),
        ..Tailorshop::default()
    };
    assert!(at(Craft::Loom).loom() && !at(Craft::Loom).wheel());
    assert!(at(Craft::SpinningWheel).wheel() && !at(Craft::SpinningWheel).loom());
    let town = Tailorshop {
        town: true,
        ..Tailorshop::default()
    };
    assert!(town.loom() && town.wheel() && town.at_bench());
    assert!(!Tailorshop::default().at_bench());
}

#[test]
fn a_process_spins_carried_fibre_with_carried_tools() {
    let wool = piece(fibre(Fibre::SheepWool, 1000), 1);
    let carried = carrying(vec![
        wool,
        tool(ItemKind::Cards, Quality::Common, 5),
        tool(ItemKind::Spindle, Quality::Common, 6),
    ]);
    let skills = Skills::default();
    let shop = Tailorshop::default();
    let checked = carried.check_tailoring(&spin(vec![Id::for_test(1)]), &shop, &skills);
    let Ok(TailorChecked::Process(checked)) = checked else {
        panic!("a process: {checked:?}")
    };
    assert_eq!(checked.processed.form.stock, Stock::Thread);
    assert_eq!(checked.steps.len(), 2);
    let twice = spin(vec![Id::for_test(1), Id::for_test(1)]);
    let refused = carried.check_tailoring(&twice, &shop, &skills);
    assert_eq!(refused.unwrap_err(), TailorRefused::NotCarried);
    let missing = spin(vec![Id::for_test(77)]);
    let refused = carried.check_tailoring(&missing, &shop, &skills);
    assert_eq!(refused.unwrap_err(), TailorRefused::NotCarried);
    let bare = carrying(vec![piece(fibre(Fibre::SheepWool, 1000), 1)]);
    let refused = bare.check_tailoring(&spin(vec![Id::for_test(1)]), &shop, &skills);
    assert_eq!(refused.unwrap_err(), TailorRefused::NoTool(Tool::Cards));
}

#[test]
fn a_making_in_town_cuts_the_cloth_and_a_vat_needs_heat() {
    let mut items = vec![wool_cloth(), linen_thread()];
    for id in 7..40 {
        items.push(dye_bottle(id, Rgb(20, 20, 160), true));
    }
    let carried = carrying(items);
    let stack = carried.find(Id::for_test(7)).expect("the bottles stacked");
    let dye_ids = vec![(Id::for_test(7), stack.count())];
    let skills = Skills::default();
    let town = Tailorshop {
        town: true,
        ..Tailorshop::default()
    };
    let checked = carried.check_tailoring(&tunic(Vec::new()), &town, &skills);
    let Ok(TailorChecked::Make(checked)) = checked else {
        panic!("a making: {checked:?}")
    };
    assert!(checked.uses.cloth[0].grams > 0 && checked.bench);
    let cold = carried.check_tailoring(&tunic(dye_ids.clone()), &town, &skills);
    assert_eq!(cold.unwrap_err(), TailorRefused::Make(MakeRefused::NoHeat));
    let warm = Tailorshop { heat: true, ..town };
    let dyed = carried.check_tailoring(&tunic(dye_ids), &warm, &skills);
    assert!(matches!(dyed, Ok(TailorChecked::Make(_))), "{dyed:?}");
}

#[test]
fn a_potion_must_be_a_potion() {
    let water = dye_bottle(7, Rgb(1, 1, 1), true);
    let carried = carrying(vec![wool_cloth(), linen_thread(), water]);
    let mut order = tunic(Vec::new());
    if let TailorJob::Make { potion, .. } = &mut order.job {
        *potion = Some(Id::for_test(7));
    }
    let town = Tailorshop {
        town: true,
        heat: true,
        ..Tailorshop::default()
    };
    let refused = carried.check_tailoring(&order, &town, &Skills::default());
    assert_eq!(refused.unwrap_err(), TailorRefused::Potion);
}
