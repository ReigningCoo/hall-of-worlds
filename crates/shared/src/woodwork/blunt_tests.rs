//! Making wooden blunt weapons (woodwork plan PR 8): wholly of the parts'
//! wood, whatever row of the family they roll.

use super::*;
use crate::blunt::{BluntForm, Family, Join, head_materials, roll_blunt};
use crate::cask::Toast;
use crate::craft::Draft;
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, Limits, RollRequest};
use crate::material::Material;
use crate::rng::Seed;

const KINDS: [ItemKind; 5] = [
    ItemKind::Club,
    ItemKind::Staff,
    ItemKind::FightingStick,
    ItemKind::Hammer,
    ItemKind::Flail,
];

fn piece(blank: Blank) -> Item {
    let cut = WoodCut {
        blank,
        green_day: None,
    };
    let id = Id::for_test(9);
    new_wood_piece(Material::Pine, cut, 60_000, Quality::Common, id, None)
}

/// What a plain draft of `kind` makes of pine with its own tools, its work
/// piece `work_piece`.
fn made(kind: ItemKind, work_piece: u64) -> Item {
    let product = Product::of(kind).unwrap();
    let draft = Draft::new(kind, None, RollRequest::NONE);
    let quality = |tool: Tool| (tool != Tool::Lathe).then_some(Quality::Common);
    let row: Vec<WoodStep> = (product.tools.iter())
        .map(|&tool| WoodStep {
            tool,
            quality: quality(tool),
        })
        .collect();
    let parts: Vec<Item> = product.parts.iter().map(|&b| piece(b)).collect();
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
            fire: true,
        },
        today: 0,
        wearer: CreatureKind::Human,
    };
    let product = making.check().unwrap();
    let work_piece = Id::for_test(work_piece.into());
    let uses = part_uses(&making, product, work_piece).unwrap();
    let history = plan_making(&making, product, &Default::default()).history;
    let (wearer, mut ids) = (CreatureKind::Human, stand_ins());
    let made = make(
        &making,
        product,
        &uses,
        history,
        Quality::Common,
        wearer,
        work_piece,
        None,
        &mut ids,
    );
    made.unwrap().item
}

fn form(item: &Item) -> &BluntForm {
    match &item.form {
        Some(ItemForm::Blunt(form)) => form,
        _ => panic!("no blunt form"),
    }
}

#[test]
fn every_wooden_family_is_rolled_with_an_oak_head() {
    for kind in KINDS {
        let family = kind.blunt_family().unwrap();
        assert!(
            head_materials(family).contains(&BLUNT_ROLL_WOOD),
            "{kind:?}"
        );
        let product = Product::of(kind).unwrap();
        assert_eq!(product.made_of(Material::Pine), BLUNT_ROLL_WOOD);
    }
}

#[test]
fn wooden_blunt_weapons_are_wholly_of_their_parts_wood() {
    for kind in KINDS {
        for work_piece in 100..140 {
            let item = made(kind, work_piece);
            assert_eq!(item.kind, kind);
            let form = form(&item);
            assert!(form.is_all_wood(), "{kind:?} {form:?}");
            assert_eq!(form.head_material, Material::Pine);
            assert_eq!(form.haft_material, Material::Pine);
        }
    }
}

#[test]
fn a_flail_is_joined_without_a_chain_and_mallets_are_made() {
    let flails = (200..240).map(|id| *form(&made(ItemKind::Flail, id)));
    assert!(flails.into_iter().all(|f| f.join != Join::Chain));
    let mallet = (200..300).any(|id| is_mallet(&made(ItemKind::Hammer, id)));
    assert!(mallet, "some hammers come out as Mallets");
}

#[test]
fn limits_are_never_kept() {
    let request = RollRequest {
        limits: Some(Limits::NONE),
        ..RollRequest::NONE
    };
    let draft = Draft::new(ItemKind::Club, None, request);
    let product = Product::of(ItemKind::Club).unwrap();
    let kept = request_for(&draft, product, product.tools);
    assert_eq!(kept.limits, None, "rolled in its own family");
}

#[test]
fn any_blunt_weapon_can_be_made_wholly_of_wood() {
    let mut rng = Seed::new(7).rng();
    for family in Family::ALL {
        for _ in 0..20 {
            let mut form = roll_blunt(&mut rng, family, Quality::Common);
            form.in_wood(Material::Ash);
            assert!(form.is_all_wood(), "{family:?} {form:?}");
        }
    }
}
