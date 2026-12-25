//! Mail, scale and lamellar (smithing plan PR 9): rings drawn and woven,
//! the mail pliers deciding mail's links, weave, rings, sleeves and style;
//! scales punched at the swage block, which decides their shape and size,
//! and backed (leather or cloth) and riveted at Fit; lamellae laced and ring
//! mail sewn with leather; weaving mail slow.

use super::*;
use crate::armour::torso::{Backing, Links, PlateSize, Rings, ScaleShape, TorsoBody, Weave};
use crate::armour::{Construction, Style};
use crate::craft::{Draft, WorkHistory, finish_seed};
use crate::crafting_bench::new_tool;
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::{Field, ItemForm, RollRequest};
use crate::material::Material;
use crate::skill::{SkillId, Skills};
use crate::stock::{Stock, StockForm, new_item};

fn draft(kind: ItemKind, request: RollRequest) -> Draft {
    Draft::new(kind, None, request)
}

fn made_of(construction: Construction) -> RollRequest {
    RollRequest {
        construction: Some(construction),
        ..RollRequest::NONE
    }
}

fn torso(construction: Construction) -> Draft {
    draft(ItemKind::TorsoArmour, made_of(construction))
}

/// `draft`'s blank of iron, shaped with `tools` (its history).
fn blank(draft: &Draft, blank: Blank, tools: &[ItemKind], id: u128) -> Item {
    let grams = product_grams(
        draft,
        Material::Iron,
        finish_seed(Id::for_test(id)),
        CreatureKind::Human,
    )
    .unwrap();
    let mut history = WorkHistory::default();
    for &tool in tools {
        history.add_step(tool, 1, Some(Quality::Common));
    }
    let ranks = (history, Quality::Common, Quality::Common);
    let grams = blank_grams(blank, grams);
    shaped(draft, Material::Iron, grams, ranks, Id::for_test(id), None)
}

fn finished(piece: &Item, draft: &Draft, steps: &[Step]) -> Item {
    finished_as(piece, draft, steps, 60)
}

fn finished_as(piece: &Item, draft: &Draft, steps: &[Step], id: u128) -> Item {
    let ids = (Id::for_test(id), None);
    let human = CreatureKind::Human;
    completed(
        piece,
        draft,
        steps,
        None,
        Quality::Common,
        human,
        ids,
        &mut stand_ins(),
    )
    .unwrap()
}

fn torso_form(item: &Item) -> crate::armour::torso::TorsoForm {
    match &item.form {
        Some(ItemForm::Torso(torso)) => *torso,
        other => panic!("a torso piece, not {other:?}"),
    }
}

fn stock(stock: Stock, material: Material, grams: u32) -> Item {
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
    new_item(form, Quality::Common, Id::for_test(21), None)
}

/// Batches of iron rivets (`part::batch`: 20 each), made at the forge.
fn rivets(id: u128) -> Item {
    let draft = draft(ItemKind::Rivets, RollRequest::NONE);
    let ranks = (WorkHistory::default(), Quality::Common, Quality::Common);
    let piece = shaped(&draft, Material::Iron, 200, ranks, Id::for_test(id), None);
    finished_as(&piece, &draft, &[], id + 1)
}

/// A smith carrying mail pliers, a vise, files and `items`.
fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory {
        size: (20, 20),
        ..Inventory::default()
    };
    let tools = [
        new_tool(Id::for_test(81), ItemKind::MailPliers, Quality::Common),
        new_tool(Id::for_test(82), ItemKind::Vise, Quality::Common),
        new_tool(Id::for_test(83), ItemKind::Files, Quality::Common),
    ];
    for item in tools.into_iter().chain(items) {
        let given = inventory.give(item, StackLimits::default(), &mut stand_ins());
        assert!(given.is_ok());
    }
    inventory
}

fn finish(draft: &Draft, steps: &[Step], hilt: Hilt) -> SmithingOrder {
    SmithingOrder {
        steps: steps.to_vec(),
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

fn fit_with(rivets: Option<Id>) -> Hilt {
    Hilt {
        wood: None,
        leather: Some(Id::for_test(21)),
        rivets,
    }
}

fn hilt_of(order: Result<SmithChecked, OrderRefused>) -> HiltTaken {
    match order.unwrap().inputs {
        SmithInputs::Finish { hilt, .. } => hilt,
        _ => panic!("finishing"),
    }
}

#[test]
fn every_location_with_mail_scale_or_lamellar_has_its_blank_and_fitting() {
    use Construction as C;
    let cases = [
        (ItemKind::TorsoArmour, C::Mail, Blank::Rings, None),
        (ItemKind::Coif, C::Mail, Blank::Rings, None),
        (ItemKind::Chausses, C::Mail, Blank::Rings, None),
        (ItemKind::Aventail, C::Mail, Blank::Rings, None),
        (
            ItemKind::TorsoArmour,
            C::RingMail,
            Blank::Rings,
            Some(Fitting::Sewn),
        ),
        (
            ItemKind::Gauntlets,
            C::RingMail,
            Blank::Rings,
            Some(Fitting::Sewn),
        ),
        (
            ItemKind::TorsoArmour,
            C::Scale,
            Blank::Scale,
            Some(Fitting::Backing),
        ),
        (
            ItemKind::LegArmour,
            C::Scale,
            Blank::Scale,
            Some(Fitting::Backing),
        ),
        (
            ItemKind::TorsoArmour,
            C::Lamellar,
            Blank::Scale,
            Some(Fitting::Lacing),
        ),
        (
            ItemKind::ShoulderArmour,
            C::Lamellar,
            Blank::Scale,
            Some(Fitting::Lacing),
        ),
        (
            ItemKind::TorsoArmour,
            C::Plate,
            Blank::Sheet,
            Some(Fitting::Straps),
        ),
    ];
    for (kind, construction, wanted, fitting) in cases {
        let draft = draft(kind, made_of(construction));
        assert_eq!(
            Blank::for_draft(&draft),
            Some(wanted),
            "{kind:?} {construction:?}"
        );
        assert_eq!(Fitting::of(&draft), fitting, "{kind:?} {construction:?}");
    }
    assert!(Blank::Rings.route().finish.contains(&Step::WeaveMail));
    assert!(Blank::Scale.route().shape.contains(&Step::Swage));
}

#[test]
fn the_mail_pliers_decide_mail_and_its_style() {
    let request = RollRequest {
        style: Some(Style::Gothic),
        links: Some(Links::Butted),
        weave: Some(Weave::SixInOne),
        rings: Some(Rings::Coarse),
        sleeves: Some(false),
        ..made_of(Construction::Mail)
    };
    let shirt = draft(ItemKind::TorsoArmour, request);
    let piece = blank(&shirt, Blank::Rings, &[ItemKind::DrawPlate], 7);
    let made = torso_form(&finished(&piece, &shirt, &[Step::WeaveMail]));
    assert_eq!(made.style, Style::Gothic);
    assert_eq!(
        made.body,
        TorsoBody::Mail {
            links: Links::Butted,
            weave: Weave::SixInOne,
            rings: Rings::Coarse,
            sleeves: false,
        }
    );
    assert_eq!(
        OPTIONS.tool_for(shirt.kind, Field::Links),
        Some(ItemKind::MailPliers)
    );
}

#[test]
fn a_japanese_weave_is_only_japanese() {
    let request = RollRequest {
        style: Some(Style::Gothic),
        weave: Some(Weave::Japanese),
        ..made_of(Construction::Mail)
    };
    let shirt = draft(ItemKind::TorsoArmour, request);
    let seed = finish_seed(Id::for_test(7));
    assert_eq!(
        product_grams(&shirt, Material::Iron, seed, CreatureKind::Human),
        None
    );
    let japanese = RollRequest {
        style: Some(Style::Japanese),
        ..request
    };
    let shirt = draft(ItemKind::TorsoArmour, japanese);
    assert!(product_grams(&shirt, Material::Iron, seed, CreatureKind::Human).is_some());
}

#[test]
fn the_swage_block_decides_scales_shape_and_size() {
    let request = RollRequest {
        scale_shape: Some(ScaleShape::Square),
        plate_size: Some(PlateSize::Large),
        ..made_of(Construction::Scale)
    };
    let coat = draft(ItemKind::TorsoArmour, request);
    let tools = [ItemKind::Anvil, ItemKind::SwageBlock];
    let piece = blank(&coat, Blank::Scale, &tools, 7);
    let made = torso_form(&finished(&piece, &coat, &[Step::Fit]));
    let TorsoBody::Scale { shape, size, .. } = made.body else {
        panic!("scale");
    };
    assert_eq!((shape, size), (ScaleShape::Square, PlateSize::Large));
    // Without the swage block in its history, they are rolled.
    assert_eq!(request_for(&coat, &[ItemKind::Vise]).scale_shape, None);
}

#[test]
fn scales_are_backed_with_leather_or_cloth_and_riveted() {
    let coat = torso(Construction::Scale);
    let piece = |id| blank(&coat, Blank::Scale, &[ItemKind::SwageBlock], id);
    let batches = || (0..10).map(|n| rivets(40 + 2 * n)).collect::<Vec<_>>();
    let stack = Id::for_test(41);
    let order = finish(&coat, &[Step::Fit], fit_with(Some(stack)));
    let linen = stock(Stock::Cloth, Material::Linen, 5000);
    let carried = carrying([vec![piece(7), linen], batches()].concat());
    let cloth = hilt_of(checked(&carried, &order));
    assert_eq!(cloth.fitting, Some(Fitting::Backing));
    // Metal scales take cloth in every style.
    assert_eq!(cloth.backing, Some(Backing::Cloth));
    let mut made = finished(&piece(7), &coat, &[Step::Fit]);
    assert!(backed(&mut made, Backing::Cloth));
    let TorsoBody::Scale { backing, .. } = torso_form(&made).body else {
        panic!("scale");
    };
    assert_eq!(backing, Backing::Cloth);
    let no_rivets = finish(&coat, &[Step::Fit], fit_with(None));
    assert_eq!(
        checked(&carried, &no_rivets).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NeedsStraps))
    );
    // Roman scales were on cloth (or mail), never leather.
    let roman = draft(
        ItemKind::TorsoArmour,
        RollRequest {
            style: Some(Style::Classical),
            ..made_of(Construction::Scale)
        },
    );
    let piece = blank(&roman, Blank::Scale, &[ItemKind::SwageBlock], 7);
    let leather = stock(Stock::Leather, Material::Leather, 5000);
    let carried = carrying([vec![piece, leather], batches()].concat());
    let order = finish(&roman, &[Step::Fit], fit_with(Some(stack)));
    assert_eq!(
        checked(&carried, &order).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::Backing))
    );
}

#[test]
fn lamellae_are_laced_and_ring_mail_sewn_with_leather_only() {
    let coat = torso(Construction::Lamellar);
    let piece = blank(&coat, Blank::Scale, &[ItemKind::SwageBlock], 7);
    let laces = stock(Stock::Leather, Material::Leather, 5000);
    let carried = carrying(vec![piece.clone(), laces, rivets(40)]);
    let laced = finish(&coat, &[Step::Fit], fit_with(None));
    assert_eq!(
        hilt_of(checked(&carried, &laced)).fitting,
        Some(Fitting::Lacing)
    );
    let riveted = finish(&coat, &[Step::Fit], fit_with(Some(Id::for_test(41))));
    assert_eq!(
        checked(&carried, &riveted).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::Unused))
    );
    let linen = stock(Stock::Cloth, Material::Linen, 5000);
    let carried = carrying(vec![piece, linen]);
    assert_eq!(
        checked(&carried, &laced).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NotLeather))
    );

    let ring_mail = torso(Construction::RingMail);
    let piece = blank(&ring_mail, Blank::Rings, &[ItemKind::DrawPlate], 7);
    let leather = stock(Stock::Leather, Material::Leather, 5000);
    let carried = carrying(vec![piece, leather]);
    let sewn = finish(&ring_mail, &[Step::WeaveMail, Step::Fit], fit_with(None));
    assert_eq!(
        hilt_of(checked(&carried, &sewn)).fitting,
        Some(Fitting::Sewn)
    );
    let unsewn = finish(&ring_mail, &[Step::WeaveMail], Hilt::default());
    assert_eq!(
        checked(&carried, &unsewn).map(|_| ()),
        Err(OrderRefused::Hilt(HiltRefused::NoFit))
    );
}

#[test]
fn mail_needs_nothing_at_fit() {
    let shirt = torso(Construction::Mail);
    let piece = blank(&shirt, Blank::Rings, &[ItemKind::DrawPlate], 7);
    let carried = carrying(vec![piece]);
    let woven = finish(&shirt, &[Step::WeaveMail], Hilt::default());
    assert_eq!(hilt_of(checked(&carried, &woven)).fitting, None);
}

#[test]
fn fittings_go_by_weight() {
    let coat = torso(Construction::Scale);
    let piece = blank(&coat, Blank::Scale, &[ItemKind::SwageBlock], 7);
    let made = finished(&piece, &coat, &[Step::Fit]);
    let grams = made.own_weight();
    let used = fitting_use(&made, Fitting::Backing);
    assert_eq!(used.rivets, grams.div_ceil(100).max(4));
    assert_eq!(used.leather, (grams * 150 / 1000).max(30));
    assert_eq!(fitting_use(&made, Fitting::Lacing).rivets, 0);
    assert_eq!(
        fitting_use(&made, Fitting::Straps),
        strap_use(&made),
        "plate's as before"
    );
}

#[test]
fn weaving_mail_is_slow() {
    assert_eq!(Step::WeaveMail.first_seconds(1200), 240);
    assert_eq!(Step::WeaveMail.first_seconds(9000), 1020);
    assert_eq!(Step::WeaveMail.first_seconds(100_000), MOST_MAIL_SECONDS);
    assert_eq!(Step::Draw.first_seconds(0), 20 * DRAW_TIMES);
    assert!(Step::WeaveMail.first_seconds(9000) > 10 * Step::Forge.first_seconds(9000));
}

#[test]
fn only_torso_pieces_and_sets_offer_their_own_parts() {
    use crate::item_form::choices;
    let common = Quality::Common;
    let mail = choices(ItemKind::TorsoArmour, common, &made_of(Construction::Mail));
    assert!(mail.links.contains(&Links::Riveted));
    assert!(mail.rings.contains(&Rings::Fine));
    assert!(mail.scale_shapes.is_empty(), "mail has no scales");
    let scale = choices(ItemKind::TorsoArmour, common, &made_of(Construction::Scale));
    assert!(!scale.scale_shapes.is_empty());
    assert!(scale.links.is_empty());
    let coif = choices(ItemKind::Coif, common, &made_of(Construction::Mail));
    assert!(coif.links.is_empty() && coif.sleeves.is_empty());
}
