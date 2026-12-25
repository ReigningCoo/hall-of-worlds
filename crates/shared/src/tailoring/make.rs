//! What a making uses and gives (tailoring plan PR 3): the cloth's grams
//! (the product's weight, offcuts on top, given back as a smaller piece),
//! the thread's (about 2% of the garment), the dye's, padding's layers,
//! and the finished item (through a work piece and `craft::finish`, so its
//! options are the draft's its tools decided), dressed in its cloth and
//! bathed in a potion if the last step was one. A garment is always cut as
//! the usual make its cloth was weighed for, however fine it comes out.

use super::dress::dress;
use super::dye_bath::{bath, ml_for};
use super::making::cloth_of;
use super::{MakeRefused, Making, Product, SEWING, Tool, padding_layers, request_for};
use crate::craft::{
    Draft, FinishRefused, MaterialUse, WorkForm, WorkHistory, finish, finish_seed,
    least_material_quality, new_work_piece, sub_root,
};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{Field, ItemForm, ItemOrder, Refused, fields, try_make_item};
use crate::rng::Seed;
use crate::skill::Skills;
use crate::stock::{StockForm, new_item};

/// Offcuts the Shears leave, in percent of the cloth kept (owner: about
/// 15%), given back as a smaller piece.
pub const OFFCUT_PERCENT: u32 = 15;
/// Thread, in thousandths of the garment's weight (owner: about 2%), and
/// at least so many grams.
pub const THREAD_PER_KG: u32 = 20;
pub const LEAST_THREAD: u32 = 2;

/// What a making takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TailorUses {
    /// Each cloth piece's share, in order.
    pub cloth: Vec<MaterialUse>,
    /// Offcuts given back, in grams.
    pub offcuts: u32,
    /// Grams of thread.
    pub thread: u32,
    /// Dye used by a Vat step, in ml.
    pub dye_ml: u32,
    /// Padding's quilted layers (none for the rest).
    pub layers: Option<u32>,
    /// Grams of Fur leather for a fur lining (PR 3b).
    pub fur: u32,
    /// Grams of gold for gold thread (PR 3b).
    pub gold: u32,
}

fn finishing_draft(making: &Making, product: &Product) -> Draft {
    Draft {
        request: request_for(making.draft, product, &making.tools()),
        ..*making.draft
    }
}

/// The product of `making` as finishing would roll it from `seed`, dressed
/// in its cloth; `None` when it can't be of it.
fn usual(making: &Making, product: &Product, seed: Seed) -> Option<Item> {
    let cloth = cloth_of(making.cloth.first()?)?;
    let draft = &finishing_draft(making, product);
    let mut request = draft.request;
    if fields(draft.kind).contains(&Field::Material) {
        request.material = Some(cloth.material);
    }
    let order = ItemOrder {
        size: draft.size,
        request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let mut ids = stand_ins();
    let mut item = try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        seed,
        None,
        &mut ids,
    )
    .ok()?;
    dress(&mut item, cloth, None).then_some(item)
}

/// What the making takes, checked against what each piece holds. The
/// weight is that of the usual make (`finish_seed` of `work_piece`, the id
/// the work piece will have).
pub fn uses(
    making: &Making,
    product: &Product,
    work_piece: Id,
    skills: &Skills,
) -> Result<TailorUses, MakeRefused> {
    let item = usual(making, product, finish_seed(work_piece)).ok_or(MakeRefused::WrongCloth)?;
    let fur = super::fur_grams(&item);
    let gold = super::gold_grams(&item);
    check_trim(making, fur, gold)?;
    // The fur and gold are part of its weight but not of its cloth.
    let grams = item.own_weight().saturating_sub(fur + gold).max(1);
    let share = grams.div_ceil(making.cloth.len().max(1) as u32);
    let cloth: Vec<MaterialUse> = (making.cloth.iter())
        .map(|_| MaterialUse {
            grams: share,
            waste_percent: OFFCUT_PERCENT,
        })
        .collect();
    let have = |part: &Item| part.stock().map_or(0, |stock| stock.grams);
    if let Some(short) =
        (making.cloth.iter().zip(&cloth)).position(|(part, used)| have(part) < used.taken())
    {
        return Err(MakeRefused::TooLittle(short));
    }
    let taken: u32 = cloth.iter().map(|used| used.taken()).sum();
    let thread = (grams * THREAD_PER_KG / 1000).max(LEAST_THREAD);
    if making
        .thread
        .and_then(Item::stock)
        .is_none_or(|form| form.grams < thread)
    {
        return Err(MakeRefused::Thread);
    }
    let dye_ml = match making.dyes.is_empty() {
        true => 0,
        false => ml_for(grams),
    };
    if bath(making.dyes).is_some_and(|(_, ml)| ml < dye_ml) {
        return Err(MakeRefused::TooLittleDye);
    }
    let layers = product
        .padded
        .then(|| padding_layers(sub_root(skills, SEWING)));
    Ok(TailorUses {
        cloth,
        offcuts: taken.saturating_sub(grams),
        thread,
        dye_ml,
        layers,
        fur,
        gold,
    })
}

/// Refuses fur or gold missing, too little, or given where none is needed.
fn check_trim(making: &Making, fur: u32, gold: u32) -> Result<(), MakeRefused> {
    let grams_of = |piece: Option<&Item>| piece.and_then(Item::stock).map(|form| form.grams);
    let short = |piece: Option<&Item>, needed: u32| {
        (needed > 0) != piece.is_some() || grams_of(piece).is_some_and(|have| have < needed)
    };
    if short(making.fur, fur) {
        return Err(MakeRefused::Fur);
    }
    if short(making.gold, gold) {
        return Err(MakeRefused::Gold);
    }
    Ok(())
}

/// The offcuts given back: a piece of the cloth weighing `uses.offcuts`, at
/// the least quality of the pieces cut; none for none.
pub fn offcuts(making: &Making, uses: &TailorUses, id: Id) -> Option<Item> {
    let first = making.cloth.first()?;
    let form: StockForm = StockForm {
        grams: uses.offcuts,
        ..cloth_of(first)?.clone()
    };
    let quality = least_material_quality(making.cloth.iter().copied());
    (uses.offcuts > 0).then(|| new_item(form, quality, id, first.made_at))
}

/// The item `making` makes at `quality` (rolled: `plan::rolled`), its work
/// piece's id `work_piece` (as given to `uses`), from cloth that gave
/// `uses`; made for `wearer`.
#[allow(clippy::too_many_arguments)]
pub fn make(
    making: &Making,
    product: &Product,
    uses: &TailorUses,
    history: WorkHistory,
    quality: Quality,
    wearer: CreatureKind,
    work_piece: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let cloth =
        (making.cloth.first().copied().and_then(cloth_of)).ok_or(FinishRefused::NotWorkPiece)?;
    let taken: u32 = uses.cloth.iter().map(|used| used.taken()).sum();
    let draft = finishing_draft(making, product);
    let form = WorkForm {
        becomes: draft.kind,
        material: cloth.material,
        grams: taken - uses.offcuts,
        materials: quality,
        history,
        stage: 1,
        construction: draft.request.construction,
        pattern: None,
        jewel: None,
        rolls: None,
        pot: None,
    };
    let piece = new_work_piece(form, quality, work_piece, made_at);
    let mut item = finish(&piece, &draft, quality, wearer, new_id(), made_at, new_id)?;
    // A finer garment would roll from longer lists than its cloth was weighed
    // for: another form, or gold thread nobody gave.
    let not_so = FinishRefused::Request(Refused(Field::Material));
    if matches!(item.form, Some(ItemForm::Clothing(_) | ItemForm::Under(_))) {
        item.form = usual(making, product, finish_seed(work_piece))
            .ok_or(not_so)?
            .form;
    }
    let dyed = bath(making.dyes).map(|(tint, _)| tint.colour);
    if !dress(&mut item, cloth, dyed) {
        return Err(not_so);
    }
    if making.tools().last() == Some(&Tool::Vat)
        && let Some(potion) = &making.potion
    {
        potion.apply(&mut item);
    }
    Ok(item)
}
