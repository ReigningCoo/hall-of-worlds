//! Making wooden shields (woodwork plan PR 9): wholly of the parts' wood,
//! whatever wooden design they roll, weighing what weighing said.

use super::*;
use crate::cask::Toast;
use crate::craft::Draft;
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::shield::{ShieldForm, WOODEN_CONSTRUCTIONS};

fn board(wood: Material) -> Item {
    let cut = WoodCut {
        blank: Blank::Board,
        green_day: None,
    };
    new_wood_piece(wood, cut, 60_000, Quality::Common, Id::for_test(9), None)
}

/// A plain shield draft made of `wood` with its own tools, its work piece
/// `work_piece`, and the grams weighing gave.
fn made(wood: Material, work_piece: u64) -> (Item, u32) {
    let product = Product::of(ItemKind::Shield).unwrap();
    let draft = Draft::new(ItemKind::Shield, None, RollRequest::NONE);
    let row: Vec<WoodStep> = (product.tools.iter())
        .map(|&tool| WoodStep {
            tool,
            quality: Some(Quality::Common),
        })
        .collect();
    let parts: Vec<Item> = product.parts.iter().map(|_| board(wood)).collect();
    let parts: Vec<&Item> = parts.iter().collect();
    let making = Making {
        draft: &draft,
        steps: &row,
        parts: &parts,
        metal: &[],
        finish: None,
        toast: Toast::Untoasted,
        place: Place {
            workbench: true,
            fire: false,
        },
        today: 0,
        wearer: CreatureKind::Human,
    };
    let product = making.check().unwrap();
    let work_piece = Id::for_test(work_piece.into());
    let uses = part_uses(&making, product, work_piece).unwrap();
    let grams: u32 = uses.iter().map(|used| used.grams).sum();
    let history = plan_making(&making, product, &Default::default()).history;
    let mut ids = stand_ins();
    let made = make(
        &making,
        product,
        &uses,
        history,
        Quality::Common,
        CreatureKind::Human,
        work_piece,
        None,
        &mut ids,
    );
    (made.unwrap().item, grams)
}

fn form(item: &Item) -> &ShieldForm {
    match &item.form {
        Some(ItemForm::Shield(form)) => form,
        _ => panic!("no shield form"),
    }
}

#[test]
fn shields_are_made_wholly_of_the_boards_wood() {
    for (n, wood) in [
        Material::Pine,
        Material::Oak,
        Material::Linden,
        Material::Ash,
    ]
    .into_iter()
    .enumerate()
    {
        for piece in 0..20 {
            let (item, _) = made(wood, n as u64 * 100 + piece);
            let shield = form(&item);
            assert!(shield.is_all_wood(), "{shield:?}");
            assert_eq!(shield.main, wood);
            assert!(WOODEN_CONSTRUCTIONS.contains(&shield.construction));
        }
    }
}

#[test]
fn weighing_and_finishing_roll_the_same_shield() {
    for piece in 0..20 {
        let (item, grams) = made(Material::Fir, piece);
        // Each part gives an equal share, rounded up.
        assert!(grams >= item.own_weight(), "{grams} {}", item.own_weight());
        assert!(
            grams - item.own_weight() < 2,
            "{grams} {}",
            item.own_weight()
        );
    }
}

#[test]
fn shields_are_joinery_from_seasoned_boards() {
    let product = Product::of(ItemKind::Shield).unwrap();
    assert!(product.wants_seasoned);
    assert!(product.tools.contains(&Tool::Mallet));
    assert!(product.parts.iter().all(|&part| part == Blank::Board));
    assert_eq!(product.made_of(Material::Pine), SHIELD_ROLL_WOOD);
}
