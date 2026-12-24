//! What a making uses and gives: the leather's grams (the product's
//! weight, plus waste) shared among the pieces, the thread's,
//! the rivets', and the finished item (through a work piece and
//! `craft::finish`, so its options are the draft's its tools decided), its
//! leather hardened or not, a batch of laces counted, and its finish.

use super::{MakeRefused, Making, Product, request_for, thread_grams};
use crate::craft::{
    Draft, FinishRefused, MaterialUse, WorkForm, WorkHistory, finish, finish_seed, new_work_piece,
};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{Field, ItemOrder, fields, try_make_item};
use crate::material::Material;
use crate::rng::Seed;

/// Offcuts, in percent of the leather kept (Claude's first guess: hides
/// are irregular).
pub const WASTE_PERCENT: u32 = 30;
/// Thread, in thousandths of the product's weight, and at least so many
/// grams (Claude's first guesses: a 1 kg boot about 10 g).
pub const THREAD_PER_KG: u32 = 10;
pub const LEAST_THREAD: u32 = 2;
/// A rivet for every so many grams of a brigandine (Claude's first guess:
/// a 9 kg brigandine 180 rivets).
pub const GRAMS_A_RIVET: u32 = 50;

/// What a making takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeatherUses {
    /// Each leather piece's share, in order.
    pub leather: Vec<MaterialUse>,
    /// Grams of thread or sinew (none when not sewn).
    pub thread: u32,
    /// Rivets, counted.
    pub rivets: u32,
}

/// The draft a product is finished from: its request cut down to what the
/// tools decided (`request_for`).
fn finishing_draft(making: &Making, product: &Product) -> Draft {
    Draft {
        request: request_for(making.draft, product, &making.tools()),
        ..*making.draft
    }
}

/// What the product of `making` would weigh made of `material`, all of a
/// batch, rolled from `seed` as finishing would; `None` when it can't be
/// made of it.
fn product_grams(
    making: &Making,
    product: &Product,
    material: Material,
    seed: Seed,
) -> Option<u32> {
    let draft = &finishing_draft(making, product);
    let mut request = draft.request;
    if fields(draft.kind).contains(&Field::Material) {
        request.material = Some(material);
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
    Some(item.ok()?.own_weight() * product.batch)
}

/// What the making takes (the product's weight in leather shared among the
/// pieces, waste on top; thread by weight; rivets by
/// weight), checked against what each holds. The weight is that of the
/// usual make (`finish_seed` of `work_piece`, the id the work piece will
/// have).
pub fn part_uses(
    making: &Making,
    product: &Product,
    work_piece: Id,
) -> Result<LeatherUses, MakeRefused> {
    let material = making.finished_material().ok_or(MakeRefused::NoLeather)?;
    let grams = product_grams(making, product, material, finish_seed(work_piece))
        .ok_or(MakeRefused::WrongLeather)?;
    let share = grams.div_ceil(making.leather.len().max(1) as u32);
    let uses: Vec<MaterialUse> = (making.leather.iter())
        .map(|_| MaterialUse {
            grams: share,
            waste_percent: WASTE_PERCENT,
        })
        .collect();
    let have = |part: &Item| part.stock().map_or(0, |stock| stock.grams);
    if let Some(short) =
        (making.leather.iter().zip(&uses)).position(|(part, used)| have(part) < used.taken())
    {
        return Err(MakeRefused::TooLittle(short));
    }
    let thread = match product.sewn {
        true => (grams * THREAD_PER_KG / 1000).max(LEAST_THREAD),
        false => 0,
    };
    if (making.thread).is_some_and(|item| thread_grams(item).unwrap_or(0) < thread) {
        return Err(MakeRefused::Thread);
    }
    let rivets = match product.riveted {
        true => grams.div_ceil(GRAMS_A_RIVET),
        false => 0,
    };
    if making.rivets() < rivets {
        return Err(MakeRefused::Rivets);
    }
    Ok(LeatherUses {
        leather: uses,
        thread,
        rivets,
    })
}

/// The item `making` makes at `quality` (rolled: `plan::rolled`), its work
/// piece's id `work_piece` (as given to `part_uses`), its history
/// `history`, from leather that gave `uses`; made for `wearer`. A batch of
/// laces comes counted.
#[allow(clippy::too_many_arguments)]
pub fn make(
    making: &Making,
    product: &Product,
    uses: &LeatherUses,
    history: WorkHistory,
    quality: Quality,
    wearer: CreatureKind,
    work_piece: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let material = (making.finished_material()).ok_or(FinishRefused::NotWorkPiece)?;
    let taken: u32 = uses.leather.iter().map(|used| used.taken()).sum();
    let draft = finishing_draft(making, product);
    let form = WorkForm {
        becomes: draft.kind,
        material,
        grams: taken,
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
    if product.batch > 1 && item.is_counted() {
        item.count = product.batch;
    }
    if let Some(liquid) = &making.finish {
        liquid.apply(&mut item);
    }
    Ok(item)
}
