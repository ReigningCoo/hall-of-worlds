//! Parts made at the forge (smithing plan PR 5): shaped from an ingot into
//! a head or bar blank, finished into the part, keeping the metal, the
//! quality rolled and a potion's quench; counted parts come as a batch.

use super::*;
use crate::craft::{Draft, WorkHistory, finish_seed};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::part::{BuckleShape, HeadOf, PartDesign, PartForm};
use crate::skill::Skills;

fn new_ids() -> impl FnMut() -> Id {
    let mut n = 100;
    move || {
        n += 1;
        Id::for_test(n)
    }
}

/// `draft` shaped from `metal` by `shaping`, then finished by `finishing`.
fn made(draft: &Draft, metal: Material, shaping: &[Step], finishing: &[Step]) -> Item {
    let blank = Blank::for_draft(draft).expect("a part has a blank");
    assert_eq!(check_shaping(blank, shaping), Ok(()));
    assert_eq!(check_finishing(blank, metal, finishing, None), Ok(()));
    let piece_id = Id::for_test(50);
    let grams =
        product_grams(draft, metal, finish_seed(piece_id), CreatureKind::Human).expect("weighs");
    let rows: Vec<SmithStep> = (shaping.iter())
        .map(|&step| SmithStep {
            step,
            quality: Some(Quality::Common),
            small_anvil: false,
        })
        .collect();
    let none = WorkHistory::default();
    let work = Work {
        steps: &rows,
        metal,
        materials: Quality::Common,
        before: &none,
        quench: None,
        draft: None,
        folds: 0,
        forge: true,
    };
    let history = plan_smithing(&work, &Skills::default()).history;
    let piece = shaped(
        draft,
        metal,
        blank_grams(blank, grams),
        (history, Quality::Common, Quality::Common),
        piece_id,
        None,
    );
    let item = completed(
        &piece,
        draft,
        finishing,
        None,
        Quality::Uncommon,
        CreatureKind::Human,
        (Id::for_test(60), None),
        &mut new_ids(),
    )
    .expect("finishes");
    // The weight measured for the ingot, when the anvil kept every option.
    if shaping.contains(&Step::Forge) {
        assert_eq!(item.own_weight() * item.count, grams, "{draft:?}");
    }
    item
}

fn part(item: &Item) -> &PartForm {
    match &item.form {
        Some(ItemForm::Part(part)) => part,
        other => panic!("not a part: {other:?}"),
    }
}

#[test]
fn parts_are_worked_from_heads_and_bars() {
    assert_eq!(Blank::of(ItemKind::WeaponHead, None), Some(Blank::Head));
    assert_eq!(Blank::of(ItemKind::Arrowheads, None), Some(Blank::Head));
    assert_eq!(Blank::of(ItemKind::Buckle, None), Some(Blank::Bar));
    assert_eq!(Blank::of(ItemKind::CaskHoops, None), Some(Blank::Bar));
    assert!(Blank::Bar.takes(ItemKind::Rivets));
    assert!(!Blank::Bar.takes(ItemKind::BoltHeads));
    assert_eq!(Blank::Bar.product_skill(), BLACKSMITHING);
}

#[test]
fn a_buckle_keeps_the_anvils_shape_and_the_ingots_metal() {
    let request = RollRequest {
        part: Some(PartDesign::Buckle(BuckleShape::Roller)),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::Buckle, None, request);
    let buckle = made(&draft, Material::Brass, &[Step::Forge], &[Step::Finish]);
    assert_eq!(buckle.quality, Some(Quality::Uncommon));
    assert_eq!(part(&buckle).name(), "Brass Roller Buckle");
    // Cast instead: no anvil, so the shape is rolled, never refused.
    let cast = made(&draft, Material::Bronze, &[Step::Found], &[]);
    assert_eq!(part(&cast).metal(), Material::Bronze);
}

#[test]
fn rivets_come_twenty_a_run() {
    let draft = Draft::new(ItemKind::Rivets, None, RollRequest::NONE);
    let rivets = made(&draft, Material::Iron, &[Step::Forge], &[]);
    assert_eq!(rivets.count, 20);
    assert_eq!(part(&rivets).name(), "Iron Rivets");
}

#[test]
fn an_axe_head_carries_the_axe_it_becomes() {
    let request = RollRequest {
        part: Some(PartDesign::Weapon(HeadOf::Axe)),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::WeaponHead, None, request);
    let head = made(&draft, Material::Iron, &[Step::Forge], &[Step::Sharpen]);
    let fitted = part(&head).fitted().expect("fitted");
    assert_eq!(HeadOf::of(fitted.becomes), Some(HeadOf::Axe));
    assert_eq!(fitted.metal(), Some(Material::Iron));
}
