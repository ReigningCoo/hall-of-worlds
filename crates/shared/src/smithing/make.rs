//! What a smithing process gives (smithing plan PR 2): the first a blank
//! (a work piece) from an ingot, weighing what the finished item will plus
//! what finishing grinds away; the second the item, finished by
//! `craft::finish` with only the options its tools decided, a potion's quench
//! leaving its weak bonus, a pattern-welded ingot's pattern carried through
//! (PR 7).

use super::{Blank, Step, request_for, used_tools, waste_percent};
use crate::craft::{
    Draft, FinishRefused, MaterialUse, Quench, WorkForm, WorkHistory, finish, new_work_piece,
};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{Field, ItemForm, ItemOrder, fields, try_make_item};
use crate::material::Material;
use crate::rng::Seed;

/// What `draft` would weigh made of `metal` at its usual make, rolled from
/// `seed` (`craft::finish_seed` of the work piece to be) with every option
/// it asks, a counted part's whole batch (`part::batch`); `None` for a draft
/// its metal can't keep to.
pub fn product_grams(draft: &Draft, metal: Material, seed: Seed) -> Option<u32> {
    let mut request = draft.request;
    if fields(draft.kind).contains(&Field::Material) {
        request.material = Some(metal);
    }
    let draft = Draft::new(draft.kind, draft.size, request);
    let order = ItemOrder {
        size: draft.size,
        request: draft.request,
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
    Some(item.ok()?.own_weight() * crate::part::batch(draft.kind))
}

/// A blank's grams for an item of `grams`: what its finishing grinds away
/// added (a blade's Sharpen).
pub fn blank_grams(blank: Blank, grams: u32) -> u32 {
    let finishing = waste_percent(blank.route().finish, 0);
    grams * (100 + finishing) / 100
}

/// What the ingot gives the first process: the blank's grams, the shaping
/// steps' waste on top.
pub fn ingot_use(blank: Blank, grams: u32, shaping: &[Step]) -> MaterialUse {
    MaterialUse {
        grams: blank_grams(blank, grams),
        waste_percent: waste_percent(shaping, 0),
    }
}

/// The blank the first process makes for `draft`, of `metal` and `grams`,
/// at `quality` (rolled), with `history` (the plan's) and `materials` (the
/// ingot's quality: the finishing plan moves it by every step again, so the
/// rolled quality isn't kept as it).
pub fn shaped(
    draft: &Draft,
    metal: Material,
    grams: u32,
    (history, materials, quality): (WorkHistory, Quality, Quality),
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    let form = WorkForm {
        becomes: draft.kind,
        material: metal,
        grams,
        materials,
        history,
        stage: 1,
        construction: draft.request.construction,
        pattern: None,
        jewel: None,
        rolls: None,
        pot: None,
    };
    new_work_piece(form, quality, id, made_at)
}

/// Keeps a pattern-welded `ingot`'s pattern on the blank shaped from it
/// (PR 7), for what it is finished into.
pub fn patterned(piece: &mut Item, ingot: &Item) {
    let pattern = ingot.stock().and_then(|stock| stock.pattern);
    if let Some(ItemForm::Work(work)) = &mut piece.form {
        work.pattern = pattern;
    }
}

/// The item the second process finishes `piece` into after `steps`, at
/// `quality` (rolled, the quench held), with `id`; a potion's quench leaves
/// its weak bonus. Armour keeps its blank's construction; a counted part
/// comes as its whole batch.
#[allow(clippy::too_many_arguments)]
pub fn completed(
    piece: &Item,
    draft: &Draft,
    steps: &[Step],
    quench: Option<&Quench>,
    quality: Quality,
    wearer: CreatureKind,
    (id, made_at): (Id, Option<MadeAt>),
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let work = piece.work().ok_or(FinishRefused::NotWorkPiece)?;
    let mut draft = *draft;
    draft.request.construction = work.construction.or(draft.request.construction);
    let request = request_for(&draft, &used_tools(&work.history, steps));
    let draft = Draft { request, ..draft };
    let mut item = finish(piece, &draft, quality, wearer, id, made_at, new_id)?;
    if let Some(liquid) = quench {
        liquid.apply(&mut item);
    }
    item.pattern = work.pattern;
    item.count = crate::part::batch(item.kind);
    Ok(item)
}
