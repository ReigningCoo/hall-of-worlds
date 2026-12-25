//! Scribe on each Grimoire row (companions' home plan PR 6): greyed, with
//! why as its tip, when the spell couldn't be written on a scroll now by
//! the rules the server keeps (`shared::spell_scroll`): castable by the
//! skills, a piece of Parchment and a bottle of Ink carried, the Mana for it.

use bevy::prelude::*;
use shared::spell::{check, spell_cost};
use shared::spell_scroll::ScribeRefused;

use super::{FORM, SpellbookTab};
use crate::character::CharacterSheet;
use crate::common::{OwnVitals, affords};
use crate::dom::Dom;
use crate::inventory::Carried;

/// What Scribe says when it can be pressed.
const SCRIBE_TIP: &str = "Write it on a scroll: Parchment, Ink and its Mana";

/// Greys each row's Scribe when it can't be done, again when that changes
/// or the rows are drawn afresh.
pub(in crate::abilities) fn grey_scribe(
    tab: Res<SpellbookTab>,
    (sheet, carried, vitals, time): (Res<CharacterSheet>, Res<Carried>, Res<OwnVitals>, Res<Time>),
    entities: Query<()>,
    mut dom: Dom,
    mut shown: Local<(u32, Vec<Option<ScribeRefused>>)>,
) {
    // Nothing to grey once the page is closed.
    if !tab.drawn_in.is_some_and(|page| entities.contains(page)) {
        return;
    }
    let now = time.elapsed_secs_f64();
    let skills = Some(&sheet.0.skills);
    let supplies = carried.0.scroll_supplies().err();
    let refusals: Vec<Option<ScribeRefused>> = (tab.listed.iter())
        .map(|(kept, _)| {
            if check(&kept.spell, skills).is_err() {
                return Some(ScribeRefused::CantCast);
            }
            if supplies.is_some() {
                return supplies;
            }
            let mana = affords(spell_cost(&kept.spell, skills), &vitals, now);
            (!mana).then_some(ScribeRefused::NoMana)
        })
        .collect();
    if shown.0 == tab.drawn && shown.1 == refusals {
        return;
    }
    for (at, refused) in refusals.iter().enumerate() {
        let id = format!("{FORM}/open.{at}");
        dom.set_flag(&id, "disabled", refused.is_some());
        dom.set(
            &id,
            "title",
            refused.map_or(SCRIBE_TIP, ScribeRefused::words),
        );
    }
    *shown = (tab.drawn, refusals);
}
