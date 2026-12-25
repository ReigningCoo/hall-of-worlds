//! Plate (smithing plan PR 8): armour from a sheet strapped and riveted at
//! Fit, from carried Strap parts (leatherwork plan PR 5) and rivets, enough
//! for its weight; its style and dye decided by the vise, its finish by the
//! files.

use super::*;
use crate::armour::Construction;
use crate::craft::{Draft, WorkHistory, finish_seed};
use crate::crafting_bench::new_tool;
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{Field, RollRequest};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn plate(kind: ItemKind, construction: Construction) -> Draft {
    let request = RollRequest {
        construction: Some(construction),
        ..RollRequest::NONE
    };
    Draft::new(kind, None, request)
}

fn cuirass() -> Draft {
    plate(ItemKind::TorsoArmour, Construction::Plate)
}

/// `draft`'s sheet of steel, as shaped at the anvil.
fn sheet(draft: &Draft, id: u128) -> Item {
    let grams = product_grams(
        draft,
        Material::Steel,
        finish_seed(Id::for_test(id)),
        CreatureKind::Human,
    )
    .unwrap();
    let ranks = (WorkHistory::default(), Quality::Common, Quality::Common);
    let grams = blank_grams(Blank::Sheet, grams);
    shaped(draft, Material::Steel, grams, ranks, Id::for_test(id), None)
}

/// A stack of Leatherwork's Strap parts (leatherwork plan PR 5).
fn straps_of(count: u32) -> Item {
    let mut item = Item::new(Id::for_test(21), ItemKind::Strap);
    item.quality = Some(Quality::Common);
    item.count = count;
    item
}

fn leather(grams: u32) -> Item {
    let form = StockForm {
        stock: Stock::Leather,
        material: Material::Leather,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(21), None)
}

/// A batch of iron rivets (`part::batch`: 20), made at the forge.
fn rivets(id: u128) -> Item {
    let draft = Draft::new(ItemKind::Rivets, None, RollRequest::NONE);
    let piece = shaped(
        &draft,
        Material::Iron,
        200,
        (WorkHistory::default(), Quality::Common, Quality::Common),
        Id::for_test(id),
        None,
    );
    let ids = (Id::for_test(id + 1), None);
    let human = CreatureKind::Human;
    let made = completed(
        &piece,
        &draft,
        &[],
        None,
        Quality::Common,
        human,
        ids,
        &mut stand_ins(),
    );
    made.unwrap()
}

/// A smith carrying stakes, a vise, files and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    // Room for a cuirass's sheet beside the rest.
    let mut inventory = Inventory {
        size: (20, 20),
        ..Inventory::default()
    };
    let tools = [
        new_tool(Id::for_test(81), ItemKind::Stakes, Quality::Common),
        new_tool(Id::for_test(82), ItemKind::Vise, Quality::Common),
        new_tool(Id::for_test(83), ItemKind::Files, Quality::Common),
    ];
    for item in tools.into_iter().chain(items) {
        let given = inventory.give(item, StackLimits::default(), &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn finish(draft: &Draft, hilt: Hilt) -> SmithingOrder {
    SmithingOrder {
        steps: vec![Step::Raise, Step::Finish, Step::Fit],
        work: SmithWork::Finish {
            piece: Id::for_test(7),
            draft: *draft,
            quench: None,
            copy: None,
            hilt,
        },
        bench: None,
        count: 1,
    }
}

fn checked(carried: &Inventory, order: &SmithingOrder) -> Result<SmithChecked, OrderRefused> {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 50);
    carried.check_smithing(order, &Smithy::default(), &skills)
}

fn straps(rivets: Option<Id>) -> Hilt {
    Hilt {
        wood: None,
        leather: Some(Id::for_test(21)),
        rivets,
    }
}

#[test]
fn armour_from_a_sheet_is_strapped() {
    assert!(strapped(&cuirass()));
    assert!(strapped(&plate(ItemKind::Helmet, Construction::Plate)));
    assert!(strapped(&plate(ItemKind::LegArmour, Construction::Splint)));
    assert!(!strapped(&plate(ItemKind::TorsoArmour, Construction::Mail)));
    let sword = Draft::new(ItemKind::Sword, None, RollRequest::NONE);
    assert!(!strapped(&sword));
}

#[test]
fn rivets_and_straps_go_by_weight() {
    let batch = rivets(40);
    assert_eq!((batch.kind, batch.count()), (ItemKind::Rivets, 20));
    let piece = sheet(&cuirass(), 7);
    let human = CreatureKind::Human;
    let ids = (Id::for_test(60), None);
    let steps = [Step::Raise, Step::Fit];
    let made = completed(
        &piece,
        &cuirass(),
        &steps,
        None,
        Quality::Common,
        human,
        ids,
        &mut stand_ins(),
    )
    .unwrap();
    let grams = made.own_weight();
    let used = strap_use(&made);
    assert_eq!(used.rivets, grams.div_ceil(GRAMS_A_RIVET));
    assert_eq!(used.straps, grams.div_ceil(GRAMS_A_STRAP).max(LEAST_STRAPS));
    assert_eq!(used.leather, 0, "plate's straps are parts");
    assert!(used.rivets > 20, "a cuirass takes more than a batch");
}

#[test]
fn plate_is_fitted_with_straps_and_rivets() {
    let carried = carrying(vec![
        sheet(&cuirass(), 7),
        straps_of(10),
        rivets(40),
        rivets(42),
    ]);
    let stack = Id::for_test(41);
    assert_eq!(carried.carried_piece(stack).map(Item::count), Some(40));
    let fitted = checked(&carried, &finish(&cuirass(), straps(Some(stack)))).unwrap();
    match fitted.inputs {
        SmithInputs::Finish { hilt, .. } => {
            assert_eq!(hilt.rivets, Some(stack));
            assert_eq!(hilt.leather, Some(Id::for_test(21)));
        }
        _ => panic!("finishing"),
    }
}

#[test]
fn plate_without_straps_or_rivets_is_refused() {
    let needs = Err(OrderRefused::Hilt(HiltRefused::NeedsStraps));
    let carried = carrying(vec![sheet(&cuirass(), 7), straps_of(10), rivets(40)]);
    let stack = Some(Id::for_test(41));
    assert_eq!(
        checked(&carried, &finish(&cuirass(), Hilt::default())).map(|_| ()),
        needs
    );
    assert_eq!(
        checked(&carried, &finish(&cuirass(), straps(None))).map(|_| ()),
        needs
    );
    let no_leather = Hilt {
        rivets: stack,
        ..Hilt::default()
    };
    assert_eq!(
        checked(&carried, &finish(&cuirass(), no_leather)).map(|_| ()),
        needs
    );
    // One batch is too few for a cuirass.
    assert_eq!(
        checked(&carried, &finish(&cuirass(), straps(stack))).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::TooLittle))
    );
    // Too few straps.
    let carried = carrying(vec![
        sheet(&cuirass(), 7),
        straps_of(1),
        rivets(40),
        rivets(42),
    ]);
    let stack = Id::for_test(41);
    assert_eq!(
        checked(&carried, &finish(&cuirass(), straps(Some(stack)))).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::TooLittle))
    );
}

#[test]
fn wood_for_plate_and_rivets_for_others_are_refused() {
    let carried = carrying(vec![
        sheet(&cuirass(), 7),
        straps_of(10),
        rivets(40),
        rivets(42),
    ]);
    let stack = Id::for_test(41);
    let mut wooden = straps(Some(stack));
    wooden.wood = Some(Id::for_test(21));
    assert!(matches!(
        checked(&carried, &finish(&cuirass(), wooden)),
        Err(OrderRefused::Hilt(_))
    ));
    let not_rivets = straps(Some(Id::for_test(81)));
    assert_eq!(
        checked(&carried, &finish(&cuirass(), not_rivets)).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NotRivets))
    );
}

#[test]
fn the_vise_decides_style_and_dye_the_files_the_finish() {
    let kind = ItemKind::TorsoArmour;
    assert_eq!(OPTIONS.tool_for(kind, Field::Style), Some(ItemKind::Vise));
    assert_eq!(OPTIONS.tool_for(kind, Field::Dye), Some(ItemKind::Vise));
    assert_eq!(OPTIONS.tool_for(kind, Field::Finish), Some(ItemKind::Files));
    assert_eq!(
        OPTIONS.decided_by(kind, ItemKind::Vise),
        vec![Field::Style, Field::Dye, Field::Sleeves]
    );
}

#[test]
fn plate_takes_strap_parts_not_leather() {
    let carried = carrying(vec![
        sheet(&cuirass(), 7),
        leather(500),
        rivets(40),
        rivets(42),
    ]);
    assert_eq!(
        checked(
            &carried,
            &finish(&cuirass(), straps(Some(Id::for_test(41))))
        )
        .map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NotStraps))
    );
}

/// A blank finished by a design that leaves its construction open still needs
/// what its own takes.
#[test]
fn a_sheet_needs_straps_whatever_the_design_leaves_open() {
    let open = Draft::new(ItemKind::TorsoArmour, None, RollRequest::NONE);
    let carried = carrying(vec![sheet(&cuirass(), 7)]);
    assert_eq!(
        checked(&carried, &finish(&open, Hilt::default())).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NeedsStraps))
    );
}
