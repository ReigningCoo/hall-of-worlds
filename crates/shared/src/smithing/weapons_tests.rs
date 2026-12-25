//! Smithing's weapons (smithing plan PR 7): blades of any smith's metal,
//! hilted at Fit with wood and leather, hafted weapons made as heads only,
//! whole blunt weapons, and a pattern-welded ingot's strength carried into
//! what it makes.

use super::*;
use crate::combat::Weapon;
use crate::craft::{Draft, finish_seed};
use crate::crafting_bench::new_tool;
use crate::creature::{CreatureKind, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{ItemForm, Limits, RollRequest, give_commission};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn stock(stock: Stock, material: Material, grams: u32, id: u128) -> Item {
    let form = StockForm {
        stock,
        material,
        source: None,
        weave: None,
        grams,
        wood: None,
        pattern: None,
        textile: None,
    };
    new_item(form, Quality::Common, Id::for_test(id), None)
}

fn hammer() -> Item {
    let mut item = Item::new(Id::for_test(80), ItemKind::CopperCoin);
    assert!(give_commission(
        &mut item,
        "Hammer",
        Size::Medium,
        &Limits::NONE
    ));
    item
}

/// A smith carrying a hammer, tongs, a grindstone, a vise and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let tools = [
        hammer(),
        new_tool(Id::for_test(81), ItemKind::Tongs, Quality::Common),
        new_tool(Id::for_test(82), ItemKind::Grindstone, Quality::Common),
        new_tool(Id::for_test(83), ItemKind::Vise, Quality::Common),
    ];
    for item in tools.into_iter().chain(items) {
        let given = inventory.give(item, StackLimits::NONE, &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_percent(SkillId::find(SMITHING).unwrap(), 50);
    skills
}

fn draft(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::NONE)
}

fn blank(kind: ItemKind, metal: Material) -> Item {
    let ranks = (Default::default(), Quality::Common, Quality::Common);
    shaped(&draft(kind), metal, 20_000, ranks, Id::for_test(7), None)
}

fn finish(kind: ItemKind, hilt: Hilt) -> SmithingOrder {
    SmithingOrder {
        steps: vec![Step::Sharpen, Step::Fit],
        work: SmithWork::Finish {
            piece: Id::for_test(7),
            draft: draft(kind),
            quench: None,
            copy: None,
            hilt,
        },
        bench: None,
        count: 1,
    }
}

fn checked(carried: &Inventory, order: &SmithingOrder) -> Result<SmithChecked, OrderRefused> {
    carried.check_smithing(order, &Smithy::default(), &skills())
}

fn made(kind: ItemKind, piece: &Item, steps: &[Step]) -> Item {
    let ids = (Id::for_test(60), None);
    let quality = Quality::Common;
    let human = CreatureKind::Human;
    let draft = draft(kind);
    completed(
        piece,
        &draft,
        steps,
        None,
        quality,
        human,
        ids,
        &mut stand_ins(),
    )
    .unwrap()
}

fn handle(item: &Item) -> Material {
    match &item.form {
        Some(ItemForm::Blade(blade)) => blade.handle_material,
        Some(ItemForm::Blunt(blunt)) => blunt.haft_material,
        _ => panic!("not a weapon"),
    }
}

#[test]
fn blades_are_smithed_of_any_metal_that_holds_an_edge() {
    for metal in [Material::Steel, Material::Bronze, Material::Mithril] {
        let seed = crate::craft::finish_seed(Id::for_test(1));
        assert!(product_grams(&draft(ItemKind::Sword), metal, seed, CreatureKind::Human).is_some());
        let sword = made(
            ItemKind::Sword,
            &blank(ItemKind::Sword, metal),
            &[Step::Fit],
        );
        match sword.form {
            Some(ItemForm::Blade(blade)) => assert_eq!(blade.blade_metal, metal),
            _ => panic!("a sword"),
        }
    }
    let seed = crate::craft::finish_seed(Id::for_test(1));
    assert_eq!(
        product_grams(
            &draft(ItemKind::Sword),
            Material::Tin,
            seed,
            CreatureKind::Human
        ),
        None
    );
}

#[test]
fn hafted_weapons_leave_the_forge_as_heads() {
    for kind in [
        ItemKind::Axe,
        ItemKind::Spear,
        ItemKind::Polearm,
        ItemKind::Mace,
        ItemKind::Hammer,
    ] {
        assert!(!made_whole(kind));
        assert_eq!(Blank::of(kind, None), None);
        assert!(Blank::ALL.iter().all(|blank| !blank.takes(kind)));
    }
    assert_eq!(Blank::of(ItemKind::Sword, None), Some(Blank::Blade));
    assert_eq!(Blank::of(ItemKind::Flail, None), Some(Blank::Head));
    assert!(Blank::Head.route().finish_may.contains(&Step::Fit));
}

#[test]
fn fit_makes_the_handle_of_wood_and_leather_or_the_metal() {
    let piece = blank(ItemKind::Longsword, Material::Steel);
    let mut sword = made(ItemKind::Longsword, &piece, &[Step::Sharpen, Step::Fit]);
    let oak = HiltOf {
        wood: Some(Material::Oak),
        leather: None,
    };
    assert!(hilted(&mut sword, oak));
    assert_eq!(handle(&sword), Material::Oak);
    let wrapped = HiltOf {
        leather: Some(Material::Leather),
        ..oak
    };
    let used = hilt_use(&sword, wrapped).unwrap();
    assert!(used.wood > 0 && used.leather >= LEAST_WRAP);
    assert!(hilted(&mut sword, wrapped));
    assert_eq!(handle(&sword), Material::Leather);
    assert!(hilted(&mut sword, HiltOf::default()));
    assert_eq!(handle(&sword), Material::Steel);
    assert_eq!(
        hilt_use(&sword, HiltOf::default()),
        Some(HiltUse::default())
    );
    let mut ingot = stock(Stock::Ingot, Material::Iron, 100, 9);
    assert!(!hilted(&mut ingot, oak));
}

#[test]
fn an_order_takes_a_plank_and_leather_only_at_fit() {
    let plank = stock(Stock::Plank, Material::Oak, 2000, 20);
    let leather = stock(Stock::Leather, Material::Leather, 500, 21);
    let piece = blank(ItemKind::Longsword, Material::Steel);
    let carried = carrying(vec![piece, plank, leather]);
    let hilt = Hilt {
        wood: Some(Id::for_test(20)),
        leather: Some(Id::for_test(21)),
        rivets: None,
    };
    let ok = checked(&carried, &finish(ItemKind::Longsword, hilt)).unwrap();
    let SmithInputs::Finish { hilt: taken, .. } = ok.inputs else {
        panic!("finishing");
    };
    assert_eq!(taken.of.wood, Some(Material::Oak));
    assert_eq!(taken.of.leather, Some(Material::Leather));
    // No Fit step: nowhere to put them.
    let mut no_fit = finish(ItemKind::Longsword, hilt);
    no_fit.steps = vec![Step::Sharpen];
    assert!(checked(&carried, &no_fit).is_err());
    // Wood and leather swapped round.
    let swapped = Hilt {
        wood: hilt.leather,
        leather: hilt.wood,
        rivets: None,
    };
    assert_eq!(
        checked(&carried, &finish(ItemKind::Longsword, swapped)).unwrap_err(),
        OrderRefused::Hilt(HiltRefused::NotWood)
    );
}

#[test]
fn a_plank_too_small_for_the_grip_is_refused() {
    let plank = stock(Stock::Plank, Material::Oak, 1, 20);
    let piece = blank(ItemKind::Longsword, Material::Iron);
    let carried = carrying(vec![piece, plank]);
    let hilt = Hilt {
        wood: Some(Id::for_test(20)),
        leather: None,
        rivets: None,
    };
    assert_eq!(
        checked(&carried, &finish(ItemKind::Longsword, hilt)).unwrap_err(),
        OrderRefused::Hilt(HiltRefused::TooLittle)
    );
}

#[test]
fn a_pattern_welded_ingots_strength_is_carried_into_the_weapon() {
    let (a, b) = ((Material::Steel, 600), (Material::Iron, 600));
    let weld = (&[Step::Weld][..], 20);
    let ingot = weld_ingot(a, b, weld, Quality::Rare, Id::for_test(3), None);
    let pattern = ingot.stock().unwrap().pattern.expect("a pattern");
    let mut piece = blank(ItemKind::Sword, Material::Steel);
    patterned(&mut piece, &ingot);
    assert_eq!(piece.work().unwrap().pattern, Some(pattern));
    let sword = made(ItemKind::Sword, &piece, &[Step::Fit]);
    assert_eq!(sword.pattern, Some(pattern));
    let weapon = Weapon::of(&sword).unwrap();
    let strength = u64::from(pattern.strength(Material::Steel));
    assert_eq!(weapon.pattern, Some(strength));
    let plain = made(
        ItemKind::Sword,
        &blank(ItemKind::Sword, Material::Steel),
        &[],
    );
    assert_eq!(Weapon::of(&plain).unwrap().pattern, None);
}

/// A dagger asked to be longer than any dagger, at no size, is refused before
/// its metal is used, never made a sword.
#[test]
fn limits_never_make_a_design_another_kind() {
    let limits = Limits {
        at_least_long: Some(8),
        ..Limits::NONE
    };
    let request = RollRequest {
        limits: Some(limits),
        ..RollRequest::NONE
    };
    let asked = Draft::new(ItemKind::Dagger, None, request);
    let smithed = super::trap::smith_draft(&asked).unwrap();
    assert_eq!(smithed.size, Some(Size::Medium));
    for id in 0..20 {
        let seed = finish_seed(Id::for_test(id));
        let grams = product_grams(&smithed, Material::Steel, seed, CreatureKind::Human);
        assert_eq!(grams, None);
    }
}
