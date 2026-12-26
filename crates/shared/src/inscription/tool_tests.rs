//! What writes in what, how long it takes, and erasing.

use super::*;
use crate::creature::Size;
use crate::durability::Condition;
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::item_form::{ItemForm, Limits, give_commission};
use crate::material::Material;
use crate::potion::{BottleForm, Liquid};

const METAL: Medium = Medium::Metal(Material::Steel);

/// A weapon by its name in the tables; a blade of `metal`.
fn weapon(id: u128, name: &str, metal: Material) -> Item {
    let mut item = Item::new(Id::for_test(id), ItemKind::CopperCoin);
    assert!(
        give_commission(&mut item, name, Size::Medium, &Limits::NONE),
        "{name}"
    );
    if let Some(ItemForm::Blade(blade)) = &mut item.form {
        blade.blade_metal = metal;
    }
    item
}

fn chisel() -> Item {
    Item::new(Id::for_test(90), ItemKind::Chisel)
}

fn way(medium: Medium, items: &[&Item]) -> Option<Way> {
    way_to_write(medium, items).map(|found| found.way)
}

#[test]
fn a_finger_does_in_dirt_and_nowhere_else() {
    assert_eq!(way(Medium::Dirt, &[]), Some(Way::Finger));
    for medium in [
        Medium::Paper,
        Medium::Wood,
        Medium::ScratchedStone,
        Medium::CutStone,
        METAL,
    ] {
        assert_eq!(way(medium, &[]), None, "{medium:?}");
    }
}

#[test]
fn cut_stone_takes_hammer_and_chisel_together() {
    let (hammer, chisel) = (weapon(1, "Hammer", Material::Iron), chisel());
    let mallet = weapon(2, "Mallet", Material::Iron);
    let sledge = weapon(3, "Sledgehammer", Material::Iron);
    assert_eq!(way(Medium::CutStone, &[&chisel]), None);
    assert_eq!(way(Medium::CutStone, &[&hammer]), None);
    assert_eq!(way(Medium::CutStone, &[&sledge, &chisel]), None);
    for striker in [&hammer, &mallet] {
        let found = way_to_write(Medium::CutStone, &[&chisel, striker]).unwrap();
        assert_eq!(found.way, Way::HammerAndChisel);
        assert_eq!(found.tools, [striker.id, chisel.id]);
    }
    assert_eq!(way(METAL, &[&hammer, &chisel]), None, "a craft's work");
}

#[test]
fn wood_takes_a_knife_or_a_chisel_quicker_with_a_hammer() {
    let (hammer, chisel) = (weapon(1, "Hammer", Material::Iron), chisel());
    let knife = weapon(2, "Athame", Material::Iron);
    assert_eq!(way(Medium::Wood, &[&knife]), Some(Way::Knife));
    assert_eq!(way(Medium::Wood, &[&knife, &chisel]), Some(Way::Chisel));
    assert_eq!(
        way(Medium::Wood, &[&knife, &chisel, &hammer]),
        Some(Way::HammerAndChisel)
    );
    let ms = |way| rune_ms(Medium::Wood, way, 50);
    assert!(ms(Way::HammerAndChisel) < ms(Way::Chisel) && ms(Way::Chisel) < ms(Way::Knife));
}

#[test]
fn only_what_is_sharp_and_harder_scratches_stone() {
    let steel = weapon(1, "Rondel Dagger", Material::Steel);
    let copper = weapon(2, "Rondel Dagger", Material::Copper);
    let hammer = weapon(3, "Hammer", Material::Iron);
    let athame = weapon(4, "Athame", Material::Iron);
    let soft_athame = weapon(5, "Athame", Material::Copper);
    let stone = Medium::ScratchedStone;
    assert_eq!(way(stone, &[&steel]), Some(Way::Point));
    assert_eq!(way(stone, &[&copper]), None);
    assert_eq!(way(stone, &[&hammer]), None);
    assert_eq!(way(stone, &[&chisel()]), Some(Way::Point));
    assert_eq!(way(stone, &[&steel, &athame]), Some(Way::Athame));
    assert_eq!(way(stone, &[&soft_athame]), None);
    assert!(rune_ms(stone, Way::Athame, 50) < rune_ms(stone, Way::Point, 50));
}

/// A bottle of Ink with this much left, or an empty one.
fn bottle(id: u128, left: Option<u8>) -> Item {
    let mut bottle = Item::new(Id::for_test(id), ItemKind::Bottle);
    let liquid = left.map(Liquid::Ink);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(liquid, 1)));
    bottle
}

#[test]
fn paper_takes_ink_from_the_emptiest_bottle() {
    let (full, low, empty) = (bottle(1, Some(9)), bottle(2, Some(2)), bottle(3, None));
    assert_eq!(way(Medium::Paper, &[&empty]), None);
    let found = way_to_write(Medium::Paper, &[&full, &empty, &low]).unwrap();
    assert_eq!((found.way, found.tools), (Way::PenAndInk, vec![low.id]));
}

#[test]
fn a_broken_tool_is_no_use() {
    let mut chisel = chisel();
    chisel.condition = Condition::new(0, 10_000);
    assert_eq!(way(Medium::Wood, &[&chisel]), None);
}

#[test]
fn a_rune_takes_ten_seconds_at_half_and_five_at_full() {
    let dirt = |percent| rune_ms(Medium::Dirt, Way::Finger, percent);
    assert_eq!([dirt(50), dirt(75), dirt(100)], [10_000, 7_500, 5_000]);
    assert_eq!([dirt(0), dirt(300)], [10_000, 5_000], "no further");
    assert!(rune_ms(Medium::CutStone, Way::HammerAndChisel, 100) > dirt(50));
}

#[test]
fn erasing_takes_as_long_as_the_design_says() {
    let seconds = |medium| erasing_ms(&Backing::new(medium, None)) / 1000;
    assert_eq!(seconds(Medium::Dirt), 2);
    assert_eq!(seconds(Medium::Wood), 10);
    assert_eq!(seconds(Medium::CutStone), 30);
    let inlaid = Backing::new(Medium::CutStone, None).inlaid(Inlay::Iron);
    assert_eq!(erasing_ms(&inlaid.unwrap()), 300_000);
    assert!(!erasing_is_heard(Medium::Dirt) && erasing_is_heard(Medium::Wood));
}

#[test]
fn erasing_takes_a_tool_that_would_do() {
    let (hammer, chisel) = (weapon(1, "Hammer", Material::Iron), chisel());
    assert!(way_to_erase(Medium::Dirt, &[]).is_some());
    for medium in [
        Medium::Wood,
        Medium::ScratchedStone,
        Medium::CutStone,
        METAL,
    ] {
        assert!(way_to_erase(medium, &[]).is_none(), "{medium:?}");
        assert!(way_to_erase(medium, &[&hammer, &chisel]).is_some());
    }
}
