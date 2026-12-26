//! What a making takes (jewellery plan PR 2): the finished item as it would
//! be made (`usual`), checking the design can be kept to and its gems have
//! settings; each row's ingot by its blank's share of that item's metal, the
//! row's waste on top.

use super::rows::split;
use super::work::Lane;
use super::{Blank, JewelJob, JewelRefused, JewelWork, Parts, request_for, waste_percent};
use crate::craft::{Draft, MaterialUse, finish_seed};
use crate::id::{Id, stand_ins};
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::{ItemForm, ItemOrder, Ornament, OrnamentKind, try_make_item};
use crate::material::Material;

/// The most stations a chain can have: what one is cast for on its own when
/// its design doesn't say how many, as its gems are only chosen later.
const MOST_STATIONS: u8 = 7;

/// What a making takes from each row's ingot (none for a row not cast).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JewelUses {
    pub top: Option<MaterialUse>,
    pub bottom: Option<MaterialUse>,
}

/// The design `draft` finished as `request_for` makes it, of `metal`, at
/// Common, rolled from `seed_id`'s finishing seed: what the making's weights
/// come from. Blanks cast without finishing are weighed as if every tool
/// would work the rest, a chain for as many stations as it may be given.
pub fn usual(
    work: &JewelWork,
    draft: &Draft,
    (parts, finishing): (&Parts, bool),
    metal: Material,
    seed_id: Id,
) -> Result<Item, JewelRefused> {
    let used = match finishing {
        true => work.used(),
        false => super::Tool::ALL.to_vec(),
    };
    let mut request = request_for(draft, parts, &used, work.gems.len());
    request.material = Some(metal);
    if !finishing
        && parts.ornament == Some(OrnamentKind::Stations)
        && draft.request.settings.is_none()
    {
        request.settings = Some(MOST_STATIONS);
    }
    let order = ItemOrder {
        size: draft.size,
        request,
        ..ItemOrder::plain(draft.kind, Quality::Common)
    };
    let seed = finish_seed(seed_id);
    let mut ids = stand_ins();
    try_make_item(&order, work.wearer, Id::stand_in(0), seed, None, &mut ids)
        .map_err(JewelRefused::Request)
}

/// A blank's grams in `item`: a ring's band all of it; a necklace's strand
/// all but what hangs from it, a mount or charm that. Stations' settings are
/// soldered onto the chain, so they are cast with it.
pub fn blank_grams(blank: Blank, item: &Item) -> u32 {
    let set: u32 = item.set_gems().map(Item::total_weight).sum();
    let whole = item.own_weight().saturating_sub(set);
    let ornament = match &item.form {
        Some(ItemForm::Necklace(necklace)) if necklace.ornament != Ornament::Stations => {
            necklace.ornament_grams_at(item.made.size)
        }
        _ => 0,
    };
    match blank {
        Blank::RingBlank | Blank::Chain | Blank::TorcBlank => whole.saturating_sub(ornament),
        Blank::Mount | Blank::Charm => ornament,
    }
    .max(1)
}

/// What a checked making takes, `seed_id` the id its first output will have
/// (the finished item's seed): refused for a design that can't be kept to,
/// more gems than settings, an ingot too small, or a blank finished into
/// something heavier than it is.
pub fn uses(work: &JewelWork, job: &JewelJob, seed_id: Id) -> Result<JewelUses, JewelRefused> {
    let JewelJob::Make {
        parts,
        top,
        bottom,
        metal,
        finishing,
    } = job
    else {
        return Ok(JewelUses::default());
    };
    let draft = work.draft.ok_or(JewelRefused::NeedsDesign)?;
    let item = usual(work, draft, (parts, *finishing), *metal, seed_id)?;
    let settings = super::settings_of(&item).map_or(0, <[_]>::len);
    if work.gems.len() > settings {
        return Err(JewelRefused::TooManyGems);
    }
    let rows = split(work.steps)?;
    let row_use = |lane: &Lane, tools: &[super::Tool], piece: Option<&Item>, row| {
        let blank = match *lane {
            Lane::Cast(blank) => blank,
            Lane::Blank(blank) if *finishing => {
                let have = piece.and_then(Item::work).map_or(0, |work| work.grams);
                return match have >= blank_grams(blank, &item) {
                    true => Ok(None),
                    false => Err(row),
                };
            }
            _ => return Ok(None),
        };
        let used = MaterialUse {
            grams: blank_grams(blank, &item),
            waste_percent: waste_percent(tools),
        };
        let have = piece.and_then(Item::stock).map_or(0, |form| form.grams);
        match have >= used.taken() {
            true => Ok(Some(used)),
            false => Err(row),
        }
    };
    Ok(JewelUses {
        top: row_use(top, &rows.top, work.top, JewelRefused::TooLittleMetal)?,
        bottom: row_use(
            bottom,
            &rows.bottom,
            work.bottom,
            JewelRefused::TooLittleMetal,
        )?,
    })
}

/// Whether `item` is a leather cord a necklace's strand can be.
pub fn is_cord(item: &Item) -> bool {
    item.kind == ItemKind::LeatherCord
}
