//! Armour over one part of a place (`hit_location`): a piece covers a part only
//! where it lies.

use super::*;
use crate::armour::Construction;
use crate::armour::arms::{Reach, Sides};
use crate::armour::legs::Cover;
use crate::body::Side;
use crate::creature::CreatureKind;
use crate::hit_location::{HitPart, PartKind, hit_parts};
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, make_item};
use crate::material::Material;
use crate::rng::Seed;
use crate::sheet::Attributes;

fn made(kind: ItemKind, seed: u64) -> Item {
    make_item(
        &ItemOrder::plain(kind, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(seed),
        None,
        &mut || Id::for_test(2),
    )
}

fn part(kind: PartKind, side: Option<Side>) -> HitPart {
    *hit_parts(CreatureKind::Human)
        .iter()
        .find(|part| part.kind == kind && part.side == side)
        .expect("a person has it")
}

fn arms(reach: Reach, sides: Sides, closed: bool) -> Item {
    let mut item = made(ItemKind::ArmArmour, 5);
    let Some(ItemForm::Arms(form)) = item.form.as_mut() else {
        panic!("arm armour has an arms form");
    };
    form.reach = reach;
    form.sides = sides;
    form.closed = closed;
    form.construction = Construction::Plate;
    form.material = Material::Steel;
    item
}

fn cover_on(item: &Item, part: &HitPart) -> u32 {
    let strong = Attributes::all(200);
    guards_on(std::slice::from_ref(item), part, &strong)
        .first()
        .map_or(0, |guard| guard.cover)
}

#[test]
fn a_vambrace_guards_the_forearm_not_the_upper_arm() {
    let left = Some(Side::Left);
    let (upper, fore) = (
        part(PartKind::UpperArm, left),
        part(PartKind::Forearm, left),
    );
    let vambrace = arms(Reach::Forearm, Sides::Both, true);
    assert_eq!(cover_on(&vambrace, &upper), 0);
    let forearm = cover_on(&vambrace, &fore);
    assert!(forearm > 800, "all the forearm but by the elbow: {forearm}");
    let whole = arms(Reach::Whole, Sides::Both, true);
    assert_eq!(cover_on(&whole, &upper), FULL_COVER);
    assert_eq!(cover_on(&whole, &fore), FULL_COVER);
    // Open behind: three quarters round.
    let open = arms(Reach::Whole, Sides::Both, false);
    assert_eq!(cover_on(&open, &fore), 750);
    // Over the place as a whole, still its share (PR 2's cover).
    assert_eq!(
        pieces(&vambrace)[0].cover_of(&part(PartKind::Hand, left)),
        pieces(&vambrace)[0].cover
    );
}

#[test]
fn a_piece_on_one_side_leaves_the_other() {
    let left_only = arms(Reach::Whole, Sides::Left, true);
    let fore = |side| part(PartKind::Forearm, Some(side));
    assert_eq!(cover_on(&left_only, &fore(Side::Left)), FULL_COVER);
    assert_eq!(cover_on(&left_only, &fore(Side::Right)), 0);
}

#[test]
fn greaves_guard_the_shins_not_the_thighs() {
    let mut item = made(ItemKind::LegArmour, 7);
    let Some(ItemForm::Legs(form)) = item.form.as_mut() else {
        panic!("leg armour has a legs form");
    };
    form.cover = Cover::Shin;
    form.sides = Sides::Both;
    form.closed = true;
    let right = Some(Side::Right);
    assert_eq!(cover_on(&item, &part(PartKind::Thigh, right)), 0);
    assert!(cover_on(&item, &part(PartKind::Shin, right)) > 900);
}

#[test]
fn a_breast_without_a_back_guards_the_chest_not_the_back() {
    let mut item = made(ItemKind::TorsoArmour, 3);
    let Some(ItemForm::Torso(form)) = item.form.as_mut() else {
        panic!("torso armour has a torso form");
    };
    form.construction = Construction::Plate;
    form.material = Material::Steel;
    form.back = false;
    if form.breast() == Some(crate::armour::torso::Breast::Discs) {
        return;
    }
    assert_eq!(cover_on(&item, &part(PartKind::Chest, None)), FULL_COVER);
    assert_eq!(cover_on(&item, &part(PartKind::Back, None)), 0);
    let Some(ItemForm::Torso(form)) = item.form.as_mut() else {
        unreachable!()
    };
    form.back = true;
    assert_eq!(cover_on(&item, &part(PartKind::Back, None)), FULL_COVER);
}
