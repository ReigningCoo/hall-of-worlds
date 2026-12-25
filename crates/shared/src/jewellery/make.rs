//! What a jewellery process gives (jewellery plan PR 2): a cut stone; a ring
//! or necklace with its gems reset; each row's blank (a work piece) when a
//! making stops short of the Burnisher; or the finished ring or necklace,
//! through a work piece and `craft::finish` (its options those its tools
//! decided, `request_for`), the cord's leather the cord's, the gems given
//! set, a potion's weak lasting bonus last.

use super::work::Lane;
use super::{
    Blank, JewelJob, JewelUses, JewelWork, Row, cut_gem, request_for, set_gems, set_made, unset,
};
use crate::craft::{
    Draft, FinishRefused, WorkForm, WorkHistory, finish, new_work_piece, rolled_from,
};
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::item::{Item, MadeAt, Quality};
use crate::item_form::{ItemForm, Strand};
use crate::material::Material;

/// A blank of `metal` weighing `grams`, at `quality` (rolled), with `history`
/// and `materials` (the ingot's quality: finishing moves it by every step
/// again, so the rolled quality isn't kept as it).
pub fn blank_piece(
    blank: Blank,
    metal: Material,
    grams: u32,
    (history, materials, quality): (WorkHistory, Quality, Quality),
    id: Id,
    made_at: Option<MadeAt>,
) -> Item {
    let form = WorkForm {
        becomes: blank.becomes(),
        material: metal,
        grams,
        materials,
        history,
        stage: 1,
        construction: None,
        pattern: None,
        jewel: Some(blank),
        rolls: None,
        pot: None,
    };
    new_work_piece(form, quality, id, made_at)
}

/// Each row's piece when a making stops short of finishing: a cast blank, or
/// the blank put in worked further (as it was if its row has no steps); each
/// with its row's own history (`row_histories`), `quality` rolled. A cast one
/// keeps `rolls`, what it was weighed by, so it is finished as it was
/// weighed.
pub fn made_blanks(
    work: &JewelWork,
    job: &JewelJob,
    uses: &JewelUses,
    (histories, quality): (&[WorkHistory; 2], Quality),
    rolls: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Vec<Item> {
    let JewelJob::Make {
        top, bottom, metal, ..
    } = job
    else {
        return Vec::new();
    };
    let rows = [
        (top, work.top, uses.top, Row::Top),
        (bottom, work.bottom, uses.bottom, Row::Bottom),
    ];
    let mut made = Vec::new();
    for ((lane, piece, used, row), history) in rows.into_iter().zip(histories) {
        let worked = work.steps.iter().any(|step| step.row == row);
        match (*lane, piece) {
            (Lane::Cast(blank), _) => {
                let grams = used.map_or(1, |used| used.grams);
                let materials = piece.and_then(|ingot| ingot.quality).unwrap_or_default();
                let done = (history.clone(), materials, quality);
                let mut piece = blank_piece(blank, *metal, grams, done, new_id(), made_at);
                rolled_from(&mut piece, rolls);
                made.push(piece);
            }
            (Lane::Blank(_), Some(piece)) if !worked => made.push(piece.clone()),
            (Lane::Blank(_), Some(piece)) => {
                let mut piece = piece.clone();
                if let Some(ItemForm::Work(form)) = &mut piece.form {
                    form.history = history.clone();
                }
                piece.quality = Some(quality);
                made.push(piece);
            }
            _ => {}
        }
    }
    made
}

/// The grams of metal going into a finished piece: each row's cast or blank.
fn metal_grams(work: &JewelWork, uses: &JewelUses) -> u32 {
    let row = |used: Option<crate::craft::MaterialUse>, piece: Option<&Item>| match used {
        Some(used) => used.grams,
        None => piece.and_then(Item::work).map_or(0, |work| work.grams),
    };
    row(uses.top, work.top) + row(uses.bottom, work.bottom)
}

/// The ring or necklace a finishing making gives, at `quality` (rolled),
/// rolled from `work_piece`'s seed (as given to `uses`), made for `wearer`.
#[allow(clippy::too_many_arguments)]
pub fn made_item(
    work: &JewelWork,
    job: &JewelJob,
    uses: &JewelUses,
    (history, quality): (&WorkHistory, Quality),
    wearer: CreatureKind,
    work_piece: Id,
    made_at: Option<MadeAt>,
    new_id: &mut impl FnMut() -> Id,
) -> Result<Item, FinishRefused> {
    let (JewelJob::Make { parts, metal, .. }, Some(draft)) = (job, work.draft) else {
        return Err(FinishRefused::NotWorkPiece);
    };
    let request = request_for(draft, parts, &work.used(), work.gems.len());
    let draft = Draft { request, ..*draft };
    let form = WorkForm {
        becomes: draft.kind,
        material: *metal,
        grams: metal_grams(work, uses),
        materials: quality,
        history: history.clone(),
        stage: 1,
        construction: None,
        pattern: None,
        jewel: None,
        rolls: None,
        pot: None,
    };
    let piece = new_work_piece(form, quality, work_piece, made_at);
    let mut item = finish(&piece, &draft, quality, wearer, new_id(), made_at, new_id)?;
    if let (Some(ItemForm::Lace(lace)), Some(ItemForm::Necklace(necklace))) =
        (work.top.and_then(|top| top.form.as_ref()), &mut item.form)
        && let Strand::Cord { leather, .. } = &mut necklace.strand
    {
        *leather = lace.leather;
    }
    set_made(
        &mut item,
        work.gems.iter().map(|&gem| gem.clone()).collect(),
    );
    if let Some(potion) = &work.potion {
        potion.apply(&mut item);
    }
    Ok(item)
}

/// The stone a cut gives, at `quality` (rolled), with `id`.
pub fn cut_stone(work: &JewelWork, job: &JewelJob, quality: Quality, id: Id) -> Option<Item> {
    let JewelJob::Cut { cut, .. } = job else {
        return None;
    };
    cut_gem(work.top?, *cut, quality, id)
}

/// A reset: the ring or necklace with every gem taken out and the gems given
/// set, and the gems it had.
pub fn reset(piece: &Item, gems: &[&Item]) -> Option<(Item, Vec<Item>)> {
    let mut piece = piece.clone();
    let old = unset(&mut piece);
    set_gems(&mut piece, gems.iter().map(|&gem| gem.clone()).collect()).ok()?;
    Some((piece, old))
}
