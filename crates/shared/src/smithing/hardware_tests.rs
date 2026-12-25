//! Tools and hardware (smithing plan PR 6): plain items from a Bar, each of
//! its own metals and with its own finishing steps; keys filed to a carried
//! key's lock; knives and axes made as blades.

use super::*;
use crate::craft::Draft;
use crate::crafting_bench::new_tool;
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{Field, ItemForm, Limits, RollRequest, fields, give_commission};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn ingot(metal: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock: Stock::Ingot,
        material: metal,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

/// A smith carrying a hammer, tongs, every finishing tool and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    let mut hammer = Item::new(Id::for_test(80), ItemKind::CopperCoin);
    assert!(give_commission(
        &mut hammer,
        "Hammer",
        Size::Medium,
        &Limits::NONE
    ));
    let tools = [
        ItemKind::Tongs,
        ItemKind::Stakes,
        ItemKind::Files,
        ItemKind::Vise,
        ItemKind::Moulds,
        ItemKind::SmithsCrucible,
    ];
    let tools = (tools.iter().enumerate())
        .map(|(n, &kind)| new_tool(Id::for_test(81 + n as u128), kind, Quality::Common));
    let mut inventory = Inventory::default();
    for item in [hammer].into_iter().chain(tools).chain(items) {
        let given = inventory.give(item, StackLimits::NONE, &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn town() -> Smithy<'static> {
    Smithy {
        bench: None,
        town: true,
        heat: ForgeHeat {
            forge: true,
            lit: true,
            always_lit: true,
        },
    }
}

fn order(steps: &[Step], work: SmithWork) -> SmithingOrder {
    SmithingOrder {
        steps: steps.to_vec(),
        work,
        bench: None,
        count: 1,
    }
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 50);
    skills
}

fn draft(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::NONE)
}

/// A bar blank for `kind` of `metal`.
fn blank(kind: ItemKind, metal: Material) -> Item {
    shaped(
        &draft(kind),
        metal,
        3000,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    )
}

fn finish(kind: ItemKind, copy: Option<Id>) -> SmithWork {
    SmithWork::Finish {
        piece: Id::for_test(7),
        draft: draft(kind),
        quench: None,
        copy,
        hilt: Hilt::default(),
    }
}

#[test]
fn every_piece_of_hardware_is_a_plain_item_from_a_bar() {
    let route = Blank::Bar.route();
    for (n, hardware) in HARDWARE.iter().enumerate() {
        let kind = hardware.kind;
        assert_eq!(Blank::of(kind, None), Some(Blank::Bar), "{kind:?}");
        assert!(Blank::Bar.takes(kind), "{kind:?}");
        assert!(!Blank::Head.takes(kind), "{kind:?}");
        // Wares keep another metal than their usual one (`shared::ware`).
        let ware = kind.usual_material().is_some();
        // A trap is its piece (traps plan PR 10, `trap.rs`).
        let trap = fields(kind) == [Field::Trap];
        assert!(
            fields(kind).is_empty() || ware || trap,
            "{kind:?} has a form"
        );
        assert!(!hardware.metals.is_empty(), "{kind:?}");
        assert!(hardware.metals.iter().all(|&m| metal_needs(m).is_some()));
        let steps = hardware.finish.iter().chain(hardware.one_of);
        for step in steps {
            assert!(route.finish_may.contains(step), "{kind:?} {step:?}");
        }
        let later = &HARDWARE[n + 1..];
        assert!(
            later.iter().all(|other| other.kind != kind),
            "{kind:?} twice"
        );
    }
    assert_eq!(Blank::Bar.product_skill(), BLACKSMITHING);
}

#[test]
fn knives_are_made_as_blades_and_axes_as_heads() {
    assert_eq!(Blank::of(ItemKind::Knife, None), Some(Blank::Blade));
    // An axe leaves the forge as a head for Woodwork to haft (PR 7).
    assert_eq!(Blank::of(ItemKind::Axe, None), None);
    assert_eq!(Blank::of(ItemKind::WeaponHead, None), Some(Blank::Head));
    assert!(fields(ItemKind::Knife).contains(&Field::Material));
}

#[test]
fn a_pan_is_shaped_only_from_its_own_metals() {
    // The town's forge lends its anvil.
    let carried = carrying(vec![ingot(Material::Copper, 5000, 1)]);
    let shape = |ingot| SmithWork::Shape {
        ingot: Id::for_test(ingot),
        draft: draft(ItemKind::Pan),
    };
    let checked = carried.check_smithing(&order(&[Step::Forge], shape(1)), &town(), &skills());
    assert!(checked.is_ok(), "{checked:?}");
    let carried = carrying(vec![ingot(Material::Tin, 5000, 1)]);
    assert_eq!(
        (carried.check_smithing(&order(&[Step::Forge], shape(1)), &town(), &skills())).unwrap_err(),
        OrderRefused::Smith(SmithRefused::WrongMetal)
    );
}

#[test]
fn a_pan_is_raised_or_filed() {
    let carried = carrying(vec![blank(ItemKind::Pan, Material::Iron)]);
    let pan = |steps: &[Step]| {
        carried.check_smithing(
            &order(steps, finish(ItemKind::Pan, None)),
            &town(),
            &skills(),
        )
    };
    assert_eq!(
        pan(&[Step::Fit]).unwrap_err(),
        OrderRefused::Smith(SmithRefused::MissingStep(Step::Raise))
    );
    assert!(pan(&[Step::Raise]).is_ok());
    let filed = pan(&[Step::Finish]).unwrap();
    let SmithInputs::Finish { piece, lock, .. } = &filed.inputs else {
        panic!("a finish");
    };
    assert_eq!(*lock, None);
    let made = completed(
        piece,
        &draft(ItemKind::Pan),
        &[Step::Finish],
        None,
        Quality::Rare,
        CreatureKind::Human,
        (Id::for_test(50), None),
        &mut stand_ins(),
    )
    .unwrap();
    assert_eq!(made.kind, ItemKind::Pan);
    assert_eq!(made.quality, Some(Quality::Rare));
}

#[test]
fn a_lantern_needs_its_fount_raised_and_its_frame_fitted() {
    let carried = carrying(vec![blank(ItemKind::Lantern, Material::Brass)]);
    let lantern = |steps: &[Step]| {
        let asked = order(steps, finish(ItemKind::Lantern, None));
        carried.check_smithing(&asked, &town(), &skills())
    };
    assert_eq!(
        lantern(&[Step::Raise]).unwrap_err(),
        OrderRefused::Smith(SmithRefused::MissingStep(Step::Fit))
    );
    assert!(lantern(&[Step::Raise, Step::Fit]).is_ok());
}

#[test]
fn a_key_is_filed_to_a_carried_keys_lock() {
    let lock = Id::for_test(600);
    let mut old = Item::new(Id::for_test(9), ItemKind::Key);
    old.form = Some(ItemForm::key(lock));
    let carried = carrying(vec![blank(ItemKind::Key, Material::Iron), old]);
    let key = |copy| {
        let asked = order(&[Step::Finish], finish(ItemKind::Key, copy));
        carried.check_smithing(&asked, &town(), &skills())
    };
    assert_eq!(key(None).unwrap_err(), OrderRefused::KeyToCopy);
    assert_eq!(
        key(Some(Id::for_test(7))).unwrap_err(),
        OrderRefused::KeyToCopy
    );
    let checked = key(Some(Id::for_test(9))).unwrap();
    let SmithInputs::Finish {
        piece, lock: to, ..
    } = &checked.inputs
    else {
        panic!("a finish");
    };
    assert_eq!(*to, Some(lock));
    let mut made = completed(
        piece,
        &draft(ItemKind::Key),
        &[Step::Finish],
        None,
        Quality::Common,
        CreatureKind::Human,
        (Id::for_test(50), None),
        &mut stand_ins(),
    )
    .unwrap();
    filed_to(&mut made, lock);
    assert_eq!(made.kind, ItemKind::Key);
    assert_eq!(key_lock(&made), Some(lock));
}

#[test]
fn only_a_key_takes_a_key_to_copy() {
    let mut old = Item::new(Id::for_test(9), ItemKind::Key);
    old.form = Some(ItemForm::key(Id::for_test(600)));
    let carried = carrying(vec![blank(ItemKind::Pan, Material::Iron), old]);
    let asked = order(&[Step::Raise], finish(ItemKind::Pan, Some(Id::for_test(9))));
    assert_eq!(
        carried
            .check_smithing(&asked, &town(), &skills())
            .unwrap_err(),
        OrderRefused::KeyToCopy
    );
}

#[test]
fn files_and_draw_plates_are_hardened_steel() {
    for kind in [ItemKind::Files, ItemKind::DrawPlate] {
        let hardware = Hardware::of(kind).unwrap();
        assert_eq!(hardware.metals, [Material::Steel]);
        assert!(hardware.finish.contains(&Step::Harden));
        assert_eq!(hardening(Material::Steel), Hardening::Quench);
    }
    assert_eq!(
        check_metal(ItemKind::Files, Material::Iron),
        Err(SmithRefused::WrongMetal)
    );
    assert_eq!(check_metal(ItemKind::Longsword, Material::Iron), Ok(()));
}

/// A trap draft asking `device` (traps plan PR 10).
fn trap_draft(device: crate::trap::Device) -> Draft {
    let request = RollRequest {
        trap: Some(crate::trap::TrapPiece::Device(device)),
        ..RollRequest::NONE
    };
    Draft::new(ItemKind::Trap, None, request)
}

#[test]
fn smiths_make_steel_traps_by_their_own_steps() {
    use crate::trap::{Device, TrapPiece};
    let shape = |device| SmithWork::Shape {
        ingot: Id::for_test(1),
        draft: trap_draft(device),
    };
    let carried = carrying(vec![ingot(Material::Iron, 5000, 1)]);
    let checked = carried.check_smithing(
        &order(&[Step::Forge], shape(Device::Caltrops)),
        &town(),
        &skills(),
    );
    assert!(checked.is_ok(), "{checked:?}");
    // A snare is Leatherwork's.
    assert_eq!(
        (carried.check_smithing(
            &order(&[Step::Forge], shape(Device::Snare)),
            &town(),
            &skills()
        ))
        .unwrap_err(),
        OrderRefused::Smith(SmithRefused::NotMade)
    );
    // A jaw trap's jaws are swaged, its spring hardened and fitted.
    let draft = trap_draft(Device::JawTrap);
    let piece = shaped(
        &draft,
        Material::Steel,
        1000,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    );
    let carried = carrying(vec![piece]);
    let finish = SmithWork::Finish {
        piece: Id::for_test(7),
        draft,
        quench: None,
        copy: None,
        hilt: Hilt::default(),
    };
    assert_eq!(
        (carried.check_smithing(&order(&[Step::Fit], finish), &town(), &skills())).unwrap_err(),
        OrderRefused::Smith(SmithRefused::MissingStep(Step::Swage))
    );
    // Caltrops are only pointed.
    let caltrops = trap_draft(Device::Caltrops);
    let blank = shaped(
        &caltrops,
        Material::Iron,
        1000,
        (Default::default(), Quality::Common, Quality::Common),
        Id::for_test(7),
        None,
    );
    let made = completed(
        &blank,
        &caltrops,
        &[Step::Sharpen],
        None,
        Quality::Common,
        CreatureKind::Human,
        (Id::for_test(50), None),
        &mut stand_ins(),
    )
    .unwrap();
    let Some(ItemForm::Trap(trap)) = &made.form else {
        panic!("a trap");
    };
    assert_eq!(trap.piece, TrapPiece::Device(Device::Caltrops));
}
