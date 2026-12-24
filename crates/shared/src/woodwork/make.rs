//! What a making uses and gives: each part's grams (the product's weight
//! shared out, plus waste), the finished item (through a work piece and
//! `craft::finish`, so its options are the draft's its tools decided), a
//! blunt weapon or shield made wholly of its wood, its finish, a cask's toast, and the
//! offcuts back as kindling.

use super::{
    MakeRefused, Making, Product, blunt_in_wood, fit_metal, fitted_draft, material_for,
    metal_grams, offcuts, request_for, shield_in_wood, wood_of,
};
use crate::cask::Toast;
use crate::craft::{
    Draft, FinishRefused, MaterialUse, WorkForm, WorkHistory, finish, finish_seed, new_work_piece,
};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{Field, ItemForm, ItemOrder, fields, try_make_item};
use crate::material::Material;
use crate::rng::Seed;

/// Offcuts and shavings, in percent of what is kept (Claude's first guess).
pub const WASTE_PERCENT: u32 = 25;

/// The draft a product is finished from: its request cut down to what the
/// tools decided, with a wooden head (`request_for`).
fn finishing_draft(making: &Making, product: &Product) -> Draft {
    let request = request_for(making.draft, product, &making.tools());
    let draft = Draft {
        request,
        ..*making.draft
    };
    fitted_draft(draft, making.metal)
}

/// What the product of `making` would weigh in `wood`, all of a batch,
/// rolled from `seed` as finishing would.
fn product_grams(making: &Making, product: &Product, wood: Material, seed: Seed) -> Option<u32> {
    let draft = &finishing_draft(making, product);
    let mut request = draft.request;
    if fields(draft.kind).contains(&Field::Material) {
        request.material = Some(material_for(product, wood, making.metal));
    }
    let order = ItemOrder {
        size: draft.size,
        request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let mut ids = stand_ins();
    let item = try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        seed,
        None,
        &mut ids,
    );
    let mut item = item.ok()?;
    in_wood(&mut item, wood, seed, making.metal);
    Some(item.own_weight() * product.batch)
}

/// What each part gives (the product's weight less its metal parts' shared
/// out, a tenth of it at least, its waste on top), checked against what
/// each holds. The weight is that of the usual
/// make (`finish_seed` of `work_piece`, the id the work piece will have).
pub fn part_uses(
    making: &Making,
    product: &Product,
    work_piece: Id,
) -> Result<Vec<MaterialUse>, MakeRefused> {
    let wood = making.parts.first().and_then(|part| wood_of(part));
    let grams = wood
        .and_then(|wood| product_grams(making, product, wood, finish_seed(work_piece)))
        .ok_or(MakeRefused::NotMade)?;
    let grams = (grams.saturating_sub(metal_grams(product, making.metal))).max(grams / 10);
    let share = grams.div_ceil(making.parts.len().max(1) as u32);
    let uses: Vec<MaterialUse> = (making.parts.iter())
        .map(|_| MaterialUse {
            grams: share,
            waste_percent: WASTE_PERCENT,
        })
        .collect();
    let have = |part: &Item| part.stock().map_or(0, |stock| stock.grams);
    match (making.parts.iter().zip(&uses)).position(|(part, used)| have(part) < used.taken()) {
        Some(short) => Err(MakeRefused::TooLittle(short)),
        None => Ok(uses),
    }
}

/// What a successful making gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Made {
    pub item: Item,
    /// The offcuts, if a whole kilogram or more.
    pub kindling: Option<Item>,
}

/// The item `making` makes at `quality` (rolled: `plan::rolled`), its work
/// piece's id `work_piece` (as given to `part_uses`), its history
/// `history`, from parts that gave `uses`; made for `wearer`.
#[allow(clippy::too_many_arguments)]
pub fn make(
    making: &Making,
    product: &Product,
    uses: &[MaterialUse],
    history: WorkHistory,
    quality: Quality,
    wearer: CreatureKind,
    work_piece: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Made, FinishRefused> {
    let wood = (making.parts.first())
        .and_then(|part| wood_of(part))
        .ok_or(FinishRefused::NotWorkPiece)?;
    let taken: u32 = uses.iter().map(|used| used.taken()).sum();
    let draft = finishing_draft(making, product);
    let form = WorkForm {
        becomes: draft.kind,
        material: material_for(product, wood, making.metal),
        grams: taken,
        materials: quality,
        history,
        stage: 1,
        construction: None,
        pattern: None,
        jewel: None,
        rolls: None,
        pot: None,
    };
    let piece = new_work_piece(form, quality, work_piece, made_at);
    let mut item = finish(&piece, &draft, quality, wearer, new_id(), made_at, new_id)?;
    in_wood(&mut item, wood, finish_seed(work_piece), making.metal);
    if product.batch > 1 && item.is_counted() {
        item.count = product.batch;
    }
    if let Some(liquid) = &making.finish {
        liquid.apply(&mut item);
    }
    toast(&mut item, making.toast);
    let lost = taken.saturating_sub(item.own_weight());
    let kindling = offcuts(wood, lost, made_at, new_id);
    Ok(Made { item, kindling })
}

/// A blunt weapon or shield made wholly of `wood` (rolled from `seed`, the
/// finishing seed), then its metal parts fitted (a hafted weapon's whole
/// form is its head's).
fn in_wood(item: &mut Item, wood: Material, seed: Seed, metal: &[&Item]) {
    blunt_in_wood(item, wood);
    shield_in_wood(item, wood, seed);
    fit_metal(item, wood, metal);
}

/// A cask's inside toasted as asked.
fn toast(item: &mut Item, toast: Toast) {
    if let Some(ItemForm::Cask(cask)) = &mut item.form {
        cask.toast = toast;
    }
}
