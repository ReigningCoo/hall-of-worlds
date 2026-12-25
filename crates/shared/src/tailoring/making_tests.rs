//! Making garments from designs (tailoring plan PR 3).

use super::tests::{dye_bottle, master, piece, steps, stock};
use super::*;
use crate::armour::{Construction, Dye};
use crate::clothing::GarmentOpt;
use crate::clothing::{Pattern, Weave};
use crate::craft::{Draft, Quench};
use crate::creature::CreatureKind;
use crate::herb::Rgb;
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, RollRequest};
use crate::material::Material;
use crate::potion::Contents;
use crate::skill::Skills;
use crate::stock::{Stock, StockForm};

fn cloth(material: Material, grams: u32, textile: Textile) -> Item {
    let form = StockForm {
        weave: Some(Weave::Plain),
        textile: Some(textile),
        ..stock(Stock::Cloth, material, grams)
    };
    piece(form, 20)
}

fn thread() -> Item {
    piece(stock(Stock::Thread, Material::Linen, 200), 21)
}

fn making<'a>(
    draft: &'a Draft,
    row: &'a [TailorStep],
    cloth: &'a [&'a Item],
    thread: Option<&'a Item>,
) -> Making<'a> {
    Making {
        draft,
        steps: row,
        cloth,
        thread,
        dyes: &[],
        fur: None,
        gold: None,
        potion: None,
        heat: true,
        bench: false,
        wearer: CreatureKind::Human,
    }
}

/// Makes a checked `making` at Common, with what it used.
fn made(making: &Making) -> (Item, TailorUses) {
    made_at(making, Quality::Common, Id::for_test(50))
}

/// Makes a checked `making` at this quality from work piece `id`, with what it
/// used.
fn made_at(making: &Making, quality: Quality, id: Id) -> (Item, TailorUses) {
    let product = making.check().unwrap();
    let skills = master();
    let uses = uses(making, &product, id, &skills).unwrap();
    let history = plan_making(making, &skills).history;
    let mut ids = stand_ins();
    let wearer = making.wearer;
    let item = make(
        making, &product, &uses, history, quality, wearer, id, None, &mut ids,
    )
    .unwrap();
    (item, uses)
}

fn draft(kind: ItemKind) -> Draft {
    Draft::new(kind, None, RollRequest::NONE)
}

#[test]
fn a_tunic_is_cut_and_sewn_in_its_cloths_colours() {
    let tunic = draft(ItemKind::Tunic);
    let red = Textile {
        colour: Some(Rgb(180, 20, 20)),
        ..Textile::default()
    };
    let wool = cloth(Material::Wool, 5_000, red);
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&wool];
    let (item, uses) = made(&making(&tunic, &row, &pieces, Some(&thread)));
    let Some(ItemForm::Clothing(form)) = &item.form else {
        panic!("a tunic")
    };
    assert_eq!(form.material, Material::Wool);
    assert_eq!(form.dye, Dye::Blend(Rgb(180, 20, 20)));
    assert_eq!((form.weave, form.pattern), (Weave::Plain, Pattern::Plain));
    let weight = item.own_weight();
    assert!(uses.cloth[0].taken() > weight);
    assert_eq!(uses.offcuts, uses.cloth[0].taken() - weight);
    assert_eq!(uses.thread, (weight * 20 / 1000).max(LEAST_THREAD));
    assert_eq!(uses.layers, None);
}

#[test]
fn a_vat_after_sewing_dyes_the_garment() {
    let shirt = draft(ItemKind::Shirt);
    let linen = cloth(Material::Linen, 5_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle, Tool::Vat]);
    let pieces = [&linen];
    let blue = dye_bottle(30, Rgb(20, 20, 160), true);
    let dyes = [&blue; 10];
    let dyed = Making {
        dyes: &dyes,
        ..making(&shirt, &row, &pieces, Some(&thread))
    };
    let (item, uses) = made(&dyed);
    let Some(ItemForm::Under(form)) = &item.form else {
        panic!("a shirt")
    };
    assert_eq!(form.dye, Dye::Blend(Rgb(20, 20, 160)));
    assert_eq!(uses.dye_ml, ml_for(item.own_weight()));
    let cold = Making {
        heat: false,
        ..dyed.clone()
    };
    assert_eq!(cold.check(), Err(MakeRefused::NoHeat));
}

#[test]
fn a_potion_bath_must_be_the_last_step() {
    let tunic = draft(ItemKind::Tunic);
    let wool = cloth(Material::Wool, 5_000, Textile::default());
    let thread = thread();
    let pieces = [&wool];
    let potion = Some(Quench::Potion(Contents::default()));
    let row = steps(&[Tool::Shears, Tool::Vat, Tool::Needle]);
    let early = Making {
        potion: potion.clone(),
        ..making(&tunic, &row, &pieces, Some(&thread))
    };
    assert_eq!(early.check(), Err(MakeRefused::Bath));
    let row = steps(&[Tool::Shears, Tool::Needle, Tool::Vat]);
    let water = Making {
        potion: Some(Quench::Water),
        ..making(&tunic, &row, &pieces, Some(&thread))
    };
    assert_eq!(water.check(), Err(MakeRefused::Bath));
    let last = Making {
        potion,
        ..making(&tunic, &row, &pieces, Some(&thread))
    };
    assert!(last.check().is_ok());
}

#[test]
fn narrow_bands_make_belts_but_not_tunics() {
    let band = Textile {
        narrow: true,
        ..Textile::default()
    };
    let wool = cloth(Material::Wool, 2_000, band);
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&wool];
    let tunic = draft(ItemKind::Tunic);
    let refused = making(&tunic, &row, &pieces, Some(&thread)).check();
    assert_eq!(refused, Err(MakeRefused::NeedsWideCloth));
    let belt = draft(ItemKind::Belt);
    assert!(making(&belt, &row, &pieces, Some(&thread)).check().is_ok());
}

#[test]
fn padding_is_quilted_in_layers_by_sewing() {
    let request = RollRequest {
        construction: Some(Construction::Padded),
        ..RollRequest::NONE
    };
    let gambeson = Draft::new(ItemKind::TorsoArmour, None, request);
    let linen = cloth(Material::Linen, 20_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&linen];
    let (item, uses) = made(&making(&gambeson, &row, &pieces, Some(&thread)));
    assert_eq!(item.kind, ItemKind::TorsoArmour);
    assert_eq!(uses.layers, Some(padding_layers(4)));
    assert_eq!(padding_layers(0), 18);
    assert_eq!(padding_layers(9), 30);
}

#[test]
fn what_goes_in_is_checked() {
    let tunic = draft(ItemKind::Tunic);
    let wool = cloth(Material::Wool, 5_000, Textile::default());
    let linen = cloth(Material::Linen, 5_000, Textile::default());
    let thread = thread();
    let check = |row: &[Tool], cloth: &[&Item], thread: Option<&Item>| {
        let row = steps(row);
        making(&tunic, &row, cloth, thread).check().map(|_| ())
    };
    let both = [Tool::Shears, Tool::Needle];
    assert_eq!(check(&both, &[&wool], Some(&thread)), Ok(()));
    assert_eq!(check(&both, &[&wool], None), Err(MakeRefused::Thread));
    assert_eq!(check(&both, &[], Some(&thread)), Err(MakeRefused::NoCloth));
    assert_eq!(
        check(&both, &[&thread], Some(&thread)),
        Err(MakeRefused::NotCloth(0))
    );
    assert_eq!(
        check(&both, &[&wool, &linen], Some(&thread)),
        Err(MakeRefused::MixedCloth)
    );
    assert_eq!(
        check(&[Tool::Shears], &[&wool], Some(&thread)),
        Err(MakeRefused::MissingTool(Tool::Needle))
    );
    assert_eq!(
        check(
            &[Tool::Shears, Tool::Needle, Tool::Spindle],
            &[&wool],
            Some(&thread)
        ),
        Err(MakeRefused::NotInMaking(Tool::Spindle))
    );
    let scrap = cloth(Material::Wool, 10, Textile::default());
    let row = steps(&both);
    let pieces = [&scrap];
    let small = making(&tunic, &row, &pieces, Some(&thread));
    let product = small.check().unwrap();
    let skills = Skills::default();
    assert_eq!(
        uses(&small, &product, Id::for_test(50), &skills),
        Err(MakeRefused::TooLittle(0))
    );
}

#[test]
fn offcuts_come_back_as_a_smaller_piece_of_the_same_cloth() {
    let tunic = draft(ItemKind::Tunic);
    let wool = cloth(Material::Wool, 5_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&wool];
    let making = making(&tunic, &row, &pieces, Some(&thread));
    let (_, used) = made(&making);
    let left = offcuts(&making, &used, Id::for_test(60)).unwrap();
    let form = left.stock().unwrap();
    assert_eq!(form.grams, used.offcuts);
    assert_eq!(form.material, Material::Wool);
}

#[test]
fn offcuts_are_as_good_as_the_poorest_piece_cut() {
    let tunic = draft(ItemKind::Tunic);
    let quality = |quality| Item {
        quality: Some(quality),
        ..cloth(Material::Wool, 5_000, Textile::default())
    };
    let (fine, poor) = (quality(Quality::Epic), quality(Quality::Poor));
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&fine, &poor];
    let making = making(&tunic, &row, &pieces, Some(&thread));
    let (_, used) = made(&making);
    let left = offcuts(&making, &used, Id::for_test(60)).unwrap();
    assert_eq!(left.quality, Some(Quality::Poor));
}

#[test]
fn a_making_takes_four_pieces_of_cloth_at_most() {
    let tunic = draft(ItemKind::Tunic);
    let wool = cloth(Material::Wool, 5_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let check = |count: usize| {
        let pieces = vec![&wool; count];
        let making = making(&tunic, &row, &pieces, Some(&thread));
        making.check().map(|_| ())
    };
    assert_eq!(check(MOST_CLOTH), Ok(()));
    assert_eq!(check(MOST_CLOTH + 1), Err(MakeRefused::TooManyPieces));
}

#[test]
fn every_product_finishes_from_a_plain_design() {
    for product in Product::all() {
        let fabric = match product.kind {
            ItemKind::Hat => Material::Felt,
            _ => Material::Linen,
        };
        let request = RollRequest {
            construction: product.construction,
            ..RollRequest::NONE
        };
        let design = Draft::new(product.kind, None, request);
        let textile = Textile {
            narrow: product.narrow,
            ..Textile::default()
        };
        let plain = cloth(fabric, 40_000, textile);
        let wool = cloth(Material::Wool, 40_000, Textile::default());
        let thread = thread();
        let row = steps(&[Tool::Shears, Tool::Needle]);
        let linen = [&plain];
        let woollen = [&wool];
        let either = [&linen[..], &woollen[..]].into_iter().any(|cloth| {
            let making = making(&design, &row, cloth, Some(&thread));
            making.check().is_ok() && uses(&making, &product, Id::for_test(50), &master()).is_ok()
        });
        assert!(either, "{:?} can't be made of linen or wool", product.kind);
    }
}

#[test]
fn a_designs_cut_and_stitching_are_kept() {
    use crate::clothing::{ClothingPiece, GarmentAsk, offers};
    use crate::rng::Seed;
    let rng = &mut Seed::new(3).rng();
    let given = offers(
        rng,
        ClothingPiece::Tunic,
        Quality::Common,
        &GarmentAsk::default(),
    );
    let length = given.iter().find(|o| o.opt == GarmentOpt::Length).unwrap();
    let wanted = length.values.last().unwrap().0;
    let request = RollRequest {
        tailored: Some(GarmentAsk::default().with(GarmentOpt::Length, wanted)),
        ..RollRequest::NONE
    };
    let tunic = Draft::new(ItemKind::Tunic, None, request);
    assert_eq!(
        OPTIONS.tool_for(ItemKind::Tunic, crate::item_form::Field::Tailored),
        Some(ItemKind::Shears)
    );
    assert_eq!(
        OPTIONS.tool_for(ItemKind::Tunic, crate::item_form::Field::Sewn),
        Some(ItemKind::Needle)
    );
    let wool = cloth(Material::Wool, 5_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&wool];
    let (item, _) = made(&making(&tunic, &row, &pieces, Some(&thread)));
    let Some(ItemForm::Clothing(form)) = &item.form else {
        panic!("a tunic")
    };
    let crate::clothing::Garment::Tunic(made) = form.garment else {
        panic!("a tunic")
    };
    assert_eq!(
        format!("{:?}", made.length),
        length.values.last().unwrap().1
    );
}

/// A design asking each option as the value named, in order, keeping the
/// options picked before each as they came.
fn asking(kind: ItemKind, wanted: &[(GarmentOpt, &str)]) -> Draft {
    use crate::clothing::{ClothingPiece, GarmentAsk};
    use crate::rng::Seed;
    use crate::underclothes::UnderPiece;
    let offers = |ask: &GarmentAsk| {
        let rng = &mut Seed::new(1).rng();
        match ClothingPiece::of(kind) {
            Some(piece) => crate::clothing::offers(rng, piece, Quality::Legendary, ask),
            None => {
                let piece = UnderPiece::of(kind).unwrap();
                crate::underclothes::offers(rng, piece, Quality::Legendary, ask)
            }
        }
    };
    let mut ask = GarmentAsk::default();
    for &(opt, name) in wanted {
        let given = offers(&ask);
        for offer in given.iter().take_while(|offer| offer.opt != opt) {
            ask = ask.with(offer.opt, offer.picked);
        }
        let offer = given.iter().find(|offer| offer.opt == opt).unwrap();
        let value = offer
            .values
            .iter()
            .find(|(_, named)| named == name)
            .unwrap()
            .0;
        ask = ask.with(opt, value);
    }
    let request = RollRequest {
        tailored: Some(ask),
        sewn: Some(ask),
        ..RollRequest::NONE
    };
    Draft::new(kind, None, request)
}

fn stock_piece(stock: Stock, material: Material, grams: u32, id: u128) -> Item {
    piece(super::tests::stock(stock, material, grams), id)
}

#[test]
fn a_fur_lining_takes_fur_leather() {
    let robe = asking(ItemKind::Robe, &[(GarmentOpt::Lining, "Fur")]);
    let silk = cloth(Material::Silk, 20_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&silk];
    let plain = making(&robe, &row, &pieces, Some(&thread));
    let skills = master();
    let product = plain.check().unwrap();
    assert_eq!(
        uses(&plain, &product, Id::for_test(50), &skills),
        Err(MakeRefused::Fur)
    );
    let fur = stock_piece(Stock::Leather, Material::Fur, 5_000, 40);
    let lined = Making {
        fur: Some(&fur),
        ..plain.clone()
    };
    let used = uses(&lined, &product, Id::for_test(50), &skills).unwrap();
    assert!(used.fur > 0);
    let (item, _) = made(&lined);
    assert_eq!(fur_grams(&item), used.fur);
    let leather = stock_piece(Stock::Leather, Material::Leather, 5_000, 41);
    let wrong = Making {
        fur: Some(&leather),
        ..plain
    };
    assert_eq!(wrong.check(), Err(MakeRefused::Fur));
}

#[test]
fn gold_thread_takes_gold() {
    let coif = asking(
        ItemKind::LinenCoif,
        &[
            (GarmentOpt::Form, "Net"),
            (GarmentOpt::Decoration, "GoldThread"),
        ],
    );
    let net = Textile {
        cloth: Some(crate::underclothes::Cloth::Net),
        ..Textile::default()
    };
    let linen = cloth(Material::Silk, 5_000, net);
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&linen];
    let plain = making(&coif, &row, &pieces, Some(&thread));
    let skills = master();
    let product = plain.check().unwrap();
    assert_eq!(
        uses(&plain, &product, Id::for_test(50), &skills),
        Err(MakeRefused::Gold)
    );
    let gold = stock_piece(Stock::Ingot, Material::Gold, 100, 42);
    let golden = Making {
        gold: Some(&gold),
        ..plain
    };
    let used = uses(&golden, &product, Id::for_test(50), &skills).unwrap();
    assert_eq!(used.gold, GOLD_THREAD_GRAMS);
    let (item, _) = made(&golden);
    assert_eq!(gold_grams(&item), GOLD_THREAD_GRAMS);
}

/// However fine it comes out, a garment is the one its cloth was weighed for:
/// never of more cloth than was cut, or with gold nobody gave.
#[test]
fn a_finer_garment_is_cut_as_its_cloth_was_weighed() {
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let thread = thread();
    let linen = cloth(Material::Linen, 10_000, Textile::default());
    let pieces = [&linen];
    for kind in [ItemKind::Tunic, ItemKind::Shirt] {
        let design = draft(kind);
        let making = making(&design, &row, &pieces, Some(&thread));
        for id in 50..80 {
            let id = Id::for_test(id);
            let (common, uses) = made_at(&making, Quality::Common, id);
            let (fine, _) = made_at(&making, Quality::Legendary, id);
            assert_eq!(fine.quality, Some(Quality::Legendary));
            assert_eq!(fine.form, common.form, "{kind:?}");
            assert_eq!((uses.gold, gold_grams(&fine)), (0, 0));
        }
    }
}

#[test]
fn cloth_is_weighed_for_the_size_of_who_wears_it() {
    let tunic = draft(ItemKind::Tunic);
    let wool = cloth(Material::Wool, 20_000, Textile::default());
    let thread = thread();
    let row = steps(&[Tool::Shears, Tool::Needle]);
    let pieces = [&wool];
    let kept = |wearer| {
        let making = Making {
            wearer,
            ..making(&tunic, &row, &pieces, Some(&thread))
        };
        let (item, uses) = made(&making);
        let taken = uses.cloth[0].taken() - uses.offcuts;
        assert_eq!(taken, item.own_weight(), "{wearer:?}");
        taken
    };
    let human = kept(CreatureKind::Human);
    assert!(kept(CreatureKind::Minotaur) > human);
    assert!(kept(CreatureKind::Halfling) < human);
}
