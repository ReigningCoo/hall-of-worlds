//! An order checked against what is carried and where (glass and pottery
//! plan PR 4): the Glass Pot and the tools from a furnace before carried
//! ones, a town's, the lehr only at a furnace, nothing hot unless it is lit,
//! and what is named carried, once.

use super::*;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::glass::GlassColour;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::RollRequest;
use crate::skill::Skills;
use crate::vessel::VesselKind;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for item in items {
        (inventory.give(item, StackLimits::default(), &mut stand_ins())).unwrap();
    }
    inventory
}

fn counted(kind: ItemKind, count: u32, id: u128) -> Item {
    let mut item = Item::new(Id::for_test(id), kind);
    item.count = count;
    item
}

fn tool(kind: ItemKind, quality: Quality, id: u128) -> Item {
    new_tool(Id::for_test(id), kind, quality)
}

/// Two Sand melted with Soda and Lime.
fn soda_melt() -> GlassblowingOrder {
    GlassblowingOrder {
        job: GlassJob::Melt {
            sand: 2,
            lime: 2,
            flux: Some(Id::for_test(2)),
            cullet: Vec::new(),
            colourant: None,
        },
        bench: None,
        count: 1,
    }
}

fn melt_stuff() -> Vec<Item> {
    vec![
        counted(ItemKind::Sand, 2, 1),
        counted(ItemKind::Soda, 2, 2),
        counted(ItemKind::Lime, 2, 3),
    ]
}

/// A cup blown from the glass with id 7.
fn cup(steps: Vec<Tool>) -> GlassblowingOrder {
    let request = RollRequest {
        vessel: Some(VesselKind::Cup),
        ..RollRequest::NONE
    };
    GlassblowingOrder {
        job: GlassJob::Blow {
            draft: Draft::new(ItemKind::Vessel, None, request),
            steps,
            glass: Id::for_test(7),
            mould: false,
        },
        bench: None,
        count: 1,
    }
}

fn clear_glass() -> Item {
    glass_piece(
        GlassColour::Clear,
        3000,
        Quality::Common,
        Id::for_test(7),
        None,
    )
}

#[test]
fn a_melt_needs_the_glass_pot_and_a_lit_furnace() {
    let skills = Skills::default();
    let carried = carrying(melt_stuff());
    let refused = carried.check_glassblowing(&soda_melt(), &Glassworks::default(), &skills);
    assert_eq!(
        refused.unwrap_err(),
        GlassOrderRefused::NoTool(Tool::GlassPot)
    );
    let pot = [tool(ItemKind::GlassPot, Quality::Rare, 10)];
    let cold = Glassworks {
        bench: Some(&pot),
        town: false,
        lit: false,
    };
    let refused = carried.check_glassblowing(&soda_melt(), &cold, &skills);
    assert_eq!(
        refused.unwrap_err(),
        GlassOrderRefused::Melt(MeltRefused::NoFurnace)
    );
    let lit = Glassworks { lit: true, ..cold };
    let Ok(GlassChecked::Melt { parts, checked, .. }) =
        carried.check_glassblowing(&soda_melt(), &lit, &skills)
    else {
        panic!("melted at a lit furnace");
    };
    assert_eq!(checked.colour, GlassColour::Clear);
    assert_eq!(parts.pot, Quality::Rare, "the furnace's pot");
}

#[test]
fn a_town_melts_with_its_own_pot_and_sand_must_be_carried() {
    let skills = Skills::default();
    let town = Glassworks {
        town: true,
        ..Glassworks::default()
    };
    let carried = carrying(melt_stuff());
    let checked = carried.check_glassblowing(&soda_melt(), &town, &skills);
    assert!(checked.is_ok_and(|checked| checked.ticks(&skills) > 0));
    let short = carrying(vec![
        counted(ItemKind::Sand, 1, 1),
        counted(ItemKind::Soda, 2, 2),
        counted(ItemKind::Lime, 2, 3),
    ]);
    let refused = short.check_glassblowing(&soda_melt(), &town, &skills);
    assert_eq!(refused.unwrap_err(), GlassOrderRefused::NotCarried);
}

#[test]
fn blowing_takes_the_furnaces_tools_and_its_lehr() {
    let skills = Skills::default();
    let tools = [
        tool(ItemKind::BlowingIron, Quality::Rare, 10),
        tool(ItemKind::Jacks, Quality::Rare, 11),
    ];
    let furnace = Glassworks {
        bench: Some(&tools),
        town: false,
        lit: true,
    };
    let carried = carrying(vec![clear_glass()]);
    let order = cup(vec![Tool::BlowingIron, Tool::Jacks, Tool::Lehr]);
    let Ok(GlassChecked::Blow { parts, used, .. }) =
        carried.check_glassblowing(&order, &furnace, &skills)
    else {
        panic!("blown at the furnace");
    };
    assert_eq!(parts.steps[0].quality, Some(Quality::Rare));
    assert_eq!(
        parts.steps[2].quality, None,
        "the lehr is the furnace's own"
    );
    assert!(used.taken() > 0);
    // Away from a furnace: no lehr, and no heat for the rest.
    let carried = carrying(vec![
        clear_glass(),
        tool(ItemKind::BlowingIron, Quality::Common, 12),
        tool(ItemKind::Jacks, Quality::Common, 13),
    ]);
    let away = Glassworks::default();
    let refused = carried.check_glassblowing(&order, &away, &skills);
    assert_eq!(refused.unwrap_err(), GlassOrderRefused::NoTool(Tool::Lehr));
    let order = cup(vec![Tool::BlowingIron, Tool::Jacks]);
    let refused = carried.check_glassblowing(&order, &away, &skills);
    assert_eq!(
        refused.unwrap_err(),
        GlassOrderRefused::Blow(BlowRefused::NoFurnace)
    );
}

#[test]
fn what_is_named_must_be_carried_once() {
    let skills = Skills::default();
    let town = Glassworks {
        town: true,
        ..Glassworks::default()
    };
    let order = cup(vec![Tool::BlowingIron, Tool::Jacks, Tool::Lehr]);
    let refused = Inventory::default().check_glassblowing(&order, &town, &skills);
    assert_eq!(refused.unwrap_err(), GlassOrderRefused::NotCarried);
    let mut twice = soda_melt();
    if let GlassJob::Melt { cullet, .. } = &mut twice.job {
        cullet.push(Id::for_test(2));
    }
    let carried = carrying(melt_stuff());
    let refused = carried.check_glassblowing(&twice, &town, &skills);
    assert_eq!(refused.unwrap_err(), GlassOrderRefused::NotCarried);
}

#[test]
fn any_vessel_is_one_the_glass_is_enough_for() {
    let town = Glassworks {
        town: true,
        ..Glassworks::default()
    };
    let mut order = cup(vec![Tool::BlowingIron, Tool::Jacks]);
    let GlassJob::Blow { draft, .. } = &mut order.job else {
        panic!("a blowing");
    };
    draft.request.vessel = None;
    for id in 100..160 {
        let mut glass = clear_glass();
        glass.id = Id::for_test(id);
        if let Some(crate::item_form::ItemForm::Stock(form)) = &mut glass.form {
            form.grams = 400;
        }
        if let GlassJob::Blow { glass: named, .. } = &mut order.job {
            *named = glass.id;
        }
        let checked = carrying(vec![glass]).check_glassblowing(&order, &town, &Skills::default());
        assert!(checked.is_ok(), "{id}: {:?}", checked.err());
    }
}
