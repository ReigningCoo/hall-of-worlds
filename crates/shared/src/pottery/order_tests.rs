//! An order checked against what is carried and where (glass and pottery
//! plan PR 4): the wheel only at a Potter's Wheel (its tools before carried
//! ones), a town's, the kiln's firing only at a Kiln, lit, and what is
//! named carried.

use super::fire_tests::greenware;
use super::form_tests::{clay, vessel_draft};
use super::*;
use crate::crafting_bench::new_tool;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::material::Material;
use crate::skill::Skills;
use crate::vessel::VesselKind;

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    for item in items {
        (inventory.give(item, StackLimits::default(), &mut stand_ins())).unwrap();
    }
    inventory
}

fn sand(count: u32) -> Item {
    let mut item = Item::new(Id::for_test(8), ItemKind::Sand);
    item.count = count;
    item
}

/// A cup thrown from the clay with id 7, tempered with `temper` Sand.
fn throw_cup(temper: u32) -> PotteryOrder {
    PotteryOrder {
        draft: vessel_draft(VesselKind::Cup),
        steps: vec![Tool::WedgingWire, Tool::Wheel],
        job: PotJob::Form {
            clay: Id::for_test(7),
            sand: temper,
            grog: 0,
        },
        bench: None,
        count: 1,
    }
}

/// The cup's Greenware (id 40) bisque-fired.
fn fire_cup() -> PotteryOrder {
    PotteryOrder {
        steps: vec![Tool::Kiln],
        job: PotJob::Fire {
            greenware: Id::for_test(40),
            glaze: None,
            colourant: None,
        },
        ..throw_cup(0)
    }
}

#[test]
fn throwing_needs_a_wheel_whose_tools_come_first() {
    let skills = Skills::default();
    let carried = carrying(vec![
        clay(Material::Earthenware, 2000),
        sand(1),
        new_tool(Id::for_test(9), ItemKind::WedgingWire, Quality::Common),
    ]);
    let away = Potshop::default();
    let refused = carried.check_pottery(&throw_cup(1), &away, &skills);
    assert_eq!(refused.unwrap_err(), PotOrderRefused::NoTool(Tool::Wheel));
    let tools = [new_tool(
        Id::for_test(10),
        ItemKind::WedgingWire,
        Quality::Rare,
    )];
    let wheel = Potshop {
        bench: Some(&tools),
        wheel: true,
        ..Potshop::default()
    };
    let Ok(PotChecked::Form { parts, used, .. }) =
        carried.check_pottery(&throw_cup(1), &wheel, &skills)
    else {
        panic!("thrown at the wheel");
    };
    assert_eq!(
        parts.steps[0].quality,
        Some(Quality::Rare),
        "the bench's wire"
    );
    assert_eq!(parts.steps[1].quality, None, "the wheel is its own");
    assert_eq!(used.temper, 1);
}

#[test]
fn a_town_throws_with_its_own_tools() {
    let skills = Skills::default();
    let carried = carrying(vec![clay(Material::Earthenware, 2000), sand(1)]);
    let town = Potshop {
        wheel: true,
        kiln: true,
        lit: true,
        town: true,
        ..Potshop::default()
    };
    let checked = carried.check_pottery(&throw_cup(1), &town, &skills);
    assert!(checked.is_ok_and(|checked| checked.ticks(&skills) > 0));
}

#[test]
fn firing_needs_a_lit_kiln() {
    let skills = Skills::default();
    let draft = vessel_draft(VesselKind::Cup);
    let carried = carrying(vec![greenware(&draft, Material::Earthenware)]);
    let away = Potshop::default();
    let refused = carried.check_pottery(&fire_cup(), &away, &skills);
    assert_eq!(refused.unwrap_err(), PotOrderRefused::NoTool(Tool::Kiln));
    let cold = Potshop {
        kiln: true,
        ..Potshop::default()
    };
    let refused = carried.check_pottery(&fire_cup(), &cold, &skills);
    assert_eq!(
        refused.unwrap_err(),
        PotOrderRefused::Fire(FireRefused::NoKiln)
    );
    let lit = Potshop { lit: true, ..cold };
    let checked = carried.check_pottery(&fire_cup(), &lit, &skills);
    assert!(matches!(checked, Ok(PotChecked::Fire { .. })));
}

#[test]
fn greenware_fires_as_the_vessel_it_was_thrown_as() {
    let mut pot = greenware(&vessel_draft(VesselKind::Cup), Material::Earthenware);
    assert_eq!(pot.name(), "Greenware Earthenware Cup");
    let kiln = Potshop {
        kiln: true,
        lit: true,
        ..Potshop::default()
    };
    let fired = |pot: &Item, vessel| {
        let mut order = fire_cup();
        order.draft.request.vessel = vessel;
        let skills = Skills::default();
        (carrying(vec![pot.clone()]).check_pottery(&order, &kiln, &skills))
            .map(|checked| checked.parts().draft.request.vessel)
    };
    assert_eq!(
        fired(&pot, Some(VesselKind::Cup)),
        Ok(Some(VesselKind::Cup))
    );
    assert_eq!(fired(&pot, None), Ok(Some(VesselKind::Cup)), "any vessel");
    assert_eq!(
        fired(&pot, Some(VesselKind::Jug)),
        Err(PotOrderRefused::Fire(FireRefused::OtherKind))
    );
    // One from an older save doesn't say, and fires as either.
    if let Some(crate::item_form::ItemForm::Work(work)) = &mut pot.form {
        work.pot = None;
    }
    assert!(fired(&pot, Some(VesselKind::Jug)).is_ok());
}

#[test]
fn more_temper_named_than_is_carried_is_as_much_as_there_is() {
    let town = Potshop {
        town: true,
        wheel: true,
        ..Potshop::default()
    };
    let check = |named, held| {
        let mut items = vec![clay(Material::Earthenware, 2000)];
        items.extend((held > 0).then(|| sand(held)));
        carrying(items).check_pottery(&throw_cup(named), &town, &Skills::default())
    };
    let Ok(PotChecked::Form { used, .. }) = check(20, 5) else {
        panic!("a cup needs less than 5 Sand");
    };
    assert!((1..=5).contains(&used.temper));
    assert_eq!(check(20, 0).unwrap_err(), PotOrderRefused::NotCarried);
}

#[test]
fn any_vessel_is_one_the_clay_is_enough_for() {
    let town = Potshop {
        town: true,
        wheel: true,
        ..Potshop::default()
    };
    let mut order = throw_cup(0);
    order.draft.request.vessel = None;
    for id in 100..160 {
        let mut lump = clay(Material::Earthenware, 300);
        lump.id = Id::for_test(id);
        if let PotJob::Form { clay, .. } = &mut order.job {
            *clay = lump.id;
        }
        let checked = carrying(vec![lump]).check_pottery(&order, &town, &Skills::default());
        assert!(checked.is_ok(), "{id}: {:?}", checked.err());
    }
}
