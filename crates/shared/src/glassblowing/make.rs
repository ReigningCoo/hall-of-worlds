//! What a blowing uses and gives: the glass the item weighs (its usual make,
//! rolled as finishing would) and the moil on top, the finished item
//! (through a work piece and `craft::finish`, so its options are the
//! draft's its tools decided, made empty), and the moil back as cullet.

use super::{BlowRefused, Blowing, glass_piece, request_for};
use crate::craft::{
    Draft, FinishRefused, MaterialUse, WorkForm, WorkHistory, finish, finish_seed, new_work_piece,
};
use crate::creature::CreatureKind;
use crate::id::{Id, stand_ins};
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{ItemOrder, try_make_item};
use crate::material::Material;
use crate::ware::Finish;

/// The moil and trimmings, in percent of what the item keeps (Claude's
/// first guess), all of it back as cullet.
pub const MOIL_PERCENT: u32 = 30;
/// The least cullet worth giving back, in grams.
pub const LEAST_CULLET_GRAMS: u32 = 20;

/// The draft a blowing is finished from: its request cut down to what the
/// tools decided, in glass.
fn finishing_draft(blowing: &Blowing) -> Draft {
    let mut request = request_for(blowing.draft, &blowing.tools());
    if crate::item_form::fields(blowing.draft.kind).contains(&crate::item_form::Field::Material) {
        request.material = Some(Material::Glass);
    }
    Draft {
        request,
        ..*blowing.draft
    }
}

/// What the item would weigh, rolled from `work_piece`'s finishing seed as
/// finishing would.
fn product_grams(blowing: &Blowing, work_piece: Id) -> Option<u32> {
    let draft = finishing_draft(blowing);
    let order = ItemOrder {
        size: draft.size,
        request: draft.request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let mut ids = stand_ins();
    let seed = finish_seed(work_piece);
    let made = try_make_item(
        &order,
        CreatureKind::Human,
        Id::stand_in(0),
        seed,
        None,
        &mut ids,
    );
    made.ok().map(|item| item.own_weight())
}

/// The glass a blowing takes (the item's weight, the moil on top), checked
/// against the piece. The weight is that of the usual make (`finish_seed`
/// of `work_piece`, the id the work piece will have).
pub fn glass_use(blowing: &Blowing, work_piece: Id) -> Result<MaterialUse, BlowRefused> {
    let grams = product_grams(blowing, work_piece).ok_or(BlowRefused::NotMade)?;
    let used = MaterialUse {
        grams,
        waste_percent: MOIL_PERCENT,
    };
    let have = blowing.glass.stock().map_or(0, |stock| stock.grams);
    match have < used.taken() {
        true => Err(BlowRefused::TooLittle),
        false => Ok(used),
    }
}

/// What a successful blowing gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blown {
    pub item: Item,
    /// The moil back as cullet of the same glass, if `LEAST_CULLET_GRAMS`
    /// or more.
    pub cullet: Option<Item>,
}

/// The item `blowing` makes at `quality` (rolled: `blow_plan::rolled`), its
/// work piece's id `work_piece` (as given to `glass_use`), its history
/// `history`, from glass that gave `used`; made for `wearer`.
#[allow(clippy::too_many_arguments)]
pub fn blow(
    blowing: &Blowing,
    used: MaterialUse,
    history: WorkHistory,
    quality: Quality,
    wearer: CreatureKind,
    work_piece: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Blown, FinishRefused> {
    let colour = blowing.colour().ok_or(FinishRefused::NotWorkPiece)?;
    let draft = finishing_draft(blowing);
    let taken = used.taken();
    let form = WorkForm {
        becomes: draft.kind,
        material: Material::Glass,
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
    item.set_finish(Finish::Glass(colour));
    let moil = taken.saturating_sub(item.own_weight());
    let glass = blowing.glass.quality.unwrap_or(Quality::Common);
    let cullet =
        (moil >= LEAST_CULLET_GRAMS).then(|| glass_piece(colour, moil, glass, new_id(), made_at));
    Ok(Blown { item, cullet })
}
