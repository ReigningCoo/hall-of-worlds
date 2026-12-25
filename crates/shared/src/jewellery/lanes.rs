//! What each row of a making does with what is put in it (jewellery plan PR
//! 2): an ingot cast into its blank (the Crucible first, the blank's own
//! tools all there), a blank made before worked on, or a leather cord for a
//! necklace's strand; and the metal of it all. Casting a mount or charm
//! alone leaves the top row empty.

use super::check::FINISHING_TOOLS;
use super::rows::Rows;
use super::work::Lane;
use super::{Blank, JewelRefused, JewelWork, Parts, Tool};
use crate::item::{Item, ItemKind};
use crate::item_form::jewellery_metals;
use crate::material::Material;
use crate::stock::Stock;

/// The top row's and bottom row's work, and the metal.
pub(super) fn check(
    work: &JewelWork,
    parts: &Parts,
    rows: &Rows,
    finishing: bool,
) -> Result<(Lane, Lane, Material), JewelRefused> {
    let finishes_here = finishing && rows.after.is_empty();
    // A mount or charm may be cast alone, the top row empty.
    let (top, top_metal) = match work.top {
        None if finishing || !rows.top.is_empty() => return Err(JewelRefused::Top),
        None => (Lane::Empty, None),
        Some(item) => {
            lane(item, parts.main_blank(), &rows.top, finishes_here).ok_or(JewelRefused::Top)??
        }
    };
    let (bottom, bottom_metal) = match (parts.extra, work.bottom) {
        (None, Some(_)) => return Err(JewelRefused::Bottom),
        (_, None) if !rows.bottom.is_empty() => return Err(JewelRefused::Bottom),
        (_, None) => (Lane::Empty, None),
        (Some(blank), Some(item)) => {
            lane(item, Some(blank), &rows.bottom, false).ok_or(JewelRefused::Bottom)??
        }
    };
    let metal = match (top_metal, bottom_metal) {
        (Some(a), Some(b)) if a != b => return Err(JewelRefused::MixedMetals),
        (a, b) => a.or(b).ok_or(match work.bottom {
            Some(_) => JewelRefused::Bottom,
            None => JewelRefused::Top,
        })?,
    };
    if !finishing {
        reworked(work.top, &rows.top)?;
        reworked(work.bottom, &rows.bottom)?;
    }
    Ok((top, bottom, metal))
}

/// Refuses working a ready blank further, without finishing it, with a tool
/// that has worked it already: each adds to its quality once.
fn reworked(item: Option<&Item>, tools: &[Tool]) -> Result<(), JewelRefused> {
    let Some(work) = item.and_then(Item::work) else {
        return Ok(());
    };
    let had = |tool: Tool| {
        let mut before = work.history.roots.iter();
        before.any(|&(kind, _)| tool.item() == Some(kind))
    };
    let again =
        (tools.iter().enumerate()).find(|&(at, &tool)| had(tool) || tools[..at].contains(&tool));
    match again {
        Some((_, &tool)) => Err(JewelRefused::Reworked(tool)),
        None => Ok(()),
    }
}

/// What a row does with `item` for `blank` (none for a cord) under `tools`:
/// `None` when the row can't take the item at all.
fn lane(
    item: &Item,
    blank: Option<Blank>,
    tools: &[Tool],
    finishes_here: bool,
) -> Option<Result<(Lane, Option<Material>), JewelRefused>> {
    if item.kind == ItemKind::LeatherCord {
        if blank.is_some() {
            return None;
        }
        return Some(match tools.first() {
            Some(&tool) => Err(JewelRefused::NotHere(tool)),
            None => Ok((Lane::Cord, None)),
        });
    }
    let blank = blank?;
    let allowed =
        |tool: Tool| blank.takes(tool) || (finishes_here && FINISHING_TOOLS.contains(&tool));
    let not_here = tools
        .iter()
        .find(|&&tool| !allowed(tool) || tool == Tool::Crucible);
    if let Some(ingot) = item.stock().filter(|form| form.stock == Stock::Ingot) {
        if !jewellery_metals().any(|metal| metal == ingot.material) {
            return None;
        }
        if ingot.plain_ingot().is_none() {
            return Some(Err(JewelRefused::Patterned));
        }
        if tools.first() != Some(&Tool::Crucible) {
            return Some(Err(JewelRefused::CrucibleFirst));
        }
        if let Some(&missing) = blank.must().iter().find(|tool| !tools.contains(tool)) {
            return Some(Err(JewelRefused::MissingTool(missing)));
        }
        let crucibles = tools.iter().filter(|&&tool| tool == Tool::Crucible).count();
        let other = tools.iter().find(|&&tool| !allowed(tool));
        return Some(match (other, crucibles) {
            (Some(&tool), _) => Err(JewelRefused::NotHere(tool)),
            (None, 1) => Ok((Lane::Cast(blank), Some(ingot.material))),
            (None, _) => Err(JewelRefused::NotHere(Tool::Crucible)),
        });
    }
    let work = item.work().filter(|work| work.jewel == Some(blank))?;
    Some(match not_here {
        Some(&tool) => Err(JewelRefused::NotHere(tool)),
        None => Ok((Lane::Blank(blank), Some(work.material))),
    })
}
