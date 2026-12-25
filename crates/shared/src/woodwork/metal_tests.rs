//! Metal-fitted woodwork (woodwork plan PR 10): Smithing's parts checked
//! against the product and plan, and what they make.

use super::*;
use crate::cask::{CaskSize, Toast};
use crate::craft::Draft;
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, RollRequest, try_make_item};
use crate::material::Material;
use crate::part::{Fitting, HeadOf, PartDesign, PartForm};
use crate::ranged::{AmmoMake, Head};
use crate::rng::Seed;
use crate::shield::{Boss, Rim};

fn piece(blank: Blank) -> Item {
    piece_of(blank, Material::Ash)
}

fn piece_of(blank: Blank, wood: Material) -> Item {
    let cut = WoodCut {
        blank,
        green_day: None,
    };
    new_wood_piece(wood, cut, 60_000, Quality::Common, Id::for_test(9), None)
}

/// A part of `kind` as `request` asks.
fn part(kind: ItemKind, request: RollRequest) -> Item {
    let order = ItemOrder {
        request,
        ..ItemOrder::plain(kind, Quality::Common)
    };
    let mut ids = stand_ins();
    let made = try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        Seed::new(3),
        None,
        &mut ids,
    );
    made.unwrap_or_else(|why| panic!("{kind:?}: {why:?}"))
}

fn design(kind: ItemKind, design: PartDesign) -> Item {
    part(
        kind,
        RollRequest {
            part: Some(design),
            ..RollRequest::NONE
        },
    )
}

/// An iron fitting.
fn fitting(fitting: Fitting) -> Item {
    let request = RollRequest {
        part: Some(PartDesign::Fitting(fitting)),
        material: Some(Material::Iron),
        ..RollRequest::NONE
    };
    part(ItemKind::Fittings, request)
}

fn heads(head: Head, count: u32) -> Item {
    let mut item = design(ItemKind::Arrowheads, PartDesign::Head(head));
    item.count = count;
    item
}

/// Makes `draft` with its product's tools and blanks at a Workbench by a
/// fire, with `metal`: the item, or why not.
fn run(draft: Draft, metal: &[Item]) -> Result<Item, MakeRefused> {
    run_in(draft, metal, Material::Ash)
}

/// The same with blanks of `wood`.
fn run_in(draft: Draft, metal: &[Item], wood: Material) -> Result<Item, MakeRefused> {
    let product = Product::for_making(draft.kind, !metal.is_empty()).ok_or(MakeRefused::NotMade)?;
    let row: Vec<WoodStep> = (product.tools.iter())
        .map(|&tool| WoodStep {
            tool,
            quality: Some(Quality::Common),
        })
        .collect();
    let parts: Vec<Item> = (product.parts.iter())
        .map(|&blank| piece_of(blank, wood))
        .collect();
    let parts: Vec<&Item> = parts.iter().collect();
    let metal: Vec<&Item> = metal.iter().collect();
    let making = Making {
        draft: &draft,
        steps: &row,
        parts: &parts,
        metal: &metal,
        finish: None,
        toast: Toast::Untoasted,
        place: Place {
            workbench: true,
            fire: true,
        },
        today: 0,
        wearer: CreatureKind::Human,
    };
    let product = making.check()?;
    let work_piece = Id::for_test(77);
    let uses = part_uses(&making, product, work_piece)?;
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
        &mut || ids(),
    );
    Ok(made.expect("finished").item)
}

fn plain(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::NONE)
}

#[test]
fn every_weapon_head_is_hafted_into_its_own_weapon() {
    for head in HeadOf::ALL {
        let item = design(ItemKind::WeaponHead, PartDesign::Weapon(head));
        let Some(PartForm::Head(fitted)) = part_form(&item) else {
            panic!("{head:?} is no head");
        };
        let made = run(plain(fitted.becomes), std::slice::from_ref(&item))
            .unwrap_or_else(|why| panic!("{head:?}: {why:?}"));
        assert_eq!(made.kind, fitted.becomes);
        assert_eq!(made.form, Some(fitted.with_wood(Material::Ash)), "{head:?}");
        assert_eq!(made.made.size, fitted.size);
    }
}

#[test]
fn a_heads_pattern_goes_with_it_onto_its_haft() {
    let mut axe = design(ItemKind::WeaponHead, PartDesign::Weapon(HeadOf::Axe));
    axe.pattern = Some(crate::smithing::Pattern {
        with: Material::Iron,
        with_percent: 50,
        folds: 5,
    });
    let becomes = part_form(&axe).and_then(PartForm::fitted).unwrap().becomes;
    let made = run(plain(becomes), std::slice::from_ref(&axe)).unwrap();
    assert_eq!(made.pattern, axe.pattern);
}

#[test]
fn a_head_of_another_kind_is_refused() {
    let axe = design(ItemKind::WeaponHead, PartDesign::Weapon(HeadOf::Axe));
    let becomes = part_form(&axe).and_then(PartForm::fitted).unwrap().becomes;
    let other = (HeadOf::ALL.into_iter())
        .map(HeadOf::kind)
        .find(|&kind| kind != becomes)
        .unwrap();
    assert_eq!(
        run(plain(other), &[axe]).err(),
        Some(MakeRefused::WrongMetal(0))
    );
}

#[test]
fn haft_fittings_go_where_the_weapon_takes_them() {
    let mace = design(ItemKind::WeaponHead, PartDesign::Weapon(HeadOf::Mace));
    let kind = part_form(&mace).and_then(PartForm::fitted).unwrap().becomes;
    let made = run(plain(kind), &[mace.clone(), fitting(Fitting::Ferrule)]).unwrap();
    let Some(ItemForm::Blunt(blunt)) = &made.form else {
        panic!("a mace is blunt");
    };
    assert!(blunt.fittings.has(crate::blunt::Fitting::Ferrule));
    // Not twice, and not a box's hinges.
    let twice = [
        mace.clone(),
        fitting(Fitting::Ferrule),
        fitting(Fitting::Ferrule),
    ];
    assert_eq!(
        run(plain(kind), &twice).err(),
        Some(MakeRefused::WrongMetal(2))
    );
    let hinges = [mace, fitting(Fitting::Hinges)];
    assert_eq!(
        run(plain(kind), &hinges).err(),
        Some(MakeRefused::WrongMetal(1))
    );
}

#[test]
fn arrows_take_a_dozen_metal_heads_of_the_head_asked() {
    let made = run(plain(ItemKind::Arrow), &[heads(Head::Bodkin, 12)]).unwrap();
    assert_eq!(made.count, 12);
    let Some(ItemForm::Ammo(ammo)) = &made.form else {
        panic!("arrows are ammunition: {:?}", made.form);
    };
    assert_eq!(ammo.make.head, Some(Head::Bodkin));
    assert_eq!(
        run(plain(ItemKind::Arrow), &[heads(Head::Bodkin, 11)]).err(),
        Some(MakeRefused::MetalCount)
    );
    let mut broad = plain(ItemKind::Arrow);
    broad.request.ammo = Some(AmmoMake {
        ammo: crate::ranged::Ammo::of_kind(ItemKind::Arrow)[0].0,
        head: Some(Head::Broadhead),
        damaged: false,
    });
    assert_eq!(
        run(broad, &[heads(Head::Bodkin, 12)]).err(),
        Some(MakeRefused::WrongMetal(0))
    );
    // A metal head with no heads given is still refused.
    assert_eq!(run(broad, &[]).err(), Some(MakeRefused::Head));
}

#[test]
fn a_cask_is_the_size_of_its_hoops() {
    let hoops = part(
        ItemKind::CaskHoops,
        RollRequest {
            cask_size: Some(CaskSize::Firkin),
            ..RollRequest::NONE
        },
    );
    let made = run_in(plain(ItemKind::Cask), &[hoops], Material::Oak).unwrap();
    let Some(ItemForm::Cask(cask)) = &made.form else {
        panic!("a cask");
    };
    assert_eq!(cask.size, CaskSize::Firkin);
    assert_eq!(cask.wood, Material::Oak);
}

#[test]
fn a_crossbow_is_stocked_from_its_prod() {
    let steel = RollRequest {
        material: Some(Material::Steel),
        ..RollRequest::NONE
    };
    let prod = part(ItemKind::CrossbowProd, steel);
    let fitted = part_form(&prod).and_then(PartForm::fitted).unwrap().clone();
    let lock = fitting(Fitting::CrossbowLock);
    let made = run(plain(fitted.becomes), &[prod, lock]).unwrap();
    assert_eq!(made.form, Some(fitted.with_wood(Material::Ash)));
}

#[test]
fn a_shield_takes_a_boss_and_a_rim() {
    let made = run(
        plain(ItemKind::Shield),
        &[fitting(Fitting::ShieldBoss), fitting(Fitting::ShieldRim)],
    )
    .unwrap();
    let Some(ItemForm::Shield(shield)) = &made.form else {
        panic!("a shield");
    };
    assert_ne!(shield.boss, Boss::None);
    assert_eq!(shield.rim, Rim::Iron);
    assert_eq!(shield.main, Material::Ash);
}

#[test]
fn hinges_make_a_box_a_step_better() {
    let draft = plain(ItemKind::SmallBox);
    let hinges = fitting(Fitting::Hinges);
    let plan = |metal: &[&Item]| {
        let product = Product::for_making(draft.kind, !metal.is_empty()).unwrap();
        let parts = [piece(Blank::Board)];
        let parts: Vec<&Item> = parts.iter().collect();
        let row: Vec<WoodStep> = (product.tools.iter())
            .map(|&tool| WoodStep {
                tool,
                quality: None,
            })
            .collect();
        let making = Making {
            draft: &draft,
            steps: &row,
            parts: &parts,
            metal,
            finish: None,
            toast: Toast::Untoasted,
            place: Place::default(),
            today: 0,
            wearer: CreatureKind::Human,
        };
        wood_steps(&making, product)
    };
    assert_eq!(plan(&[&hinges]), plan(&[]) + FITTED_STEPS);
    assert!(run(draft, &[hinges]).is_ok());
}

#[test]
fn every_fitted_product_has_its_own_tools_and_blanks() {
    for product in FITTED.iter().chain([&HAFTED]) {
        assert!(!product.tools.is_empty(), "{:?}", product.kind);
        assert!(
            product.tools.contains(&Tool::Mallet),
            "{:?}: Joinery fits it",
            product.kind
        );
        assert!(
            !(product.metal.is_empty() && product.extras.is_empty()),
            "{:?}",
            product.kind
        );
    }
}
