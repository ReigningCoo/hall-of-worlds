//! What the player does on the Grimoire (`craft_panel::book_press`): the
//! star marks a favourite or not; Scribe writes it on a scroll; Edit puts the spell on the Magic panel's
//! Design tab to be changed (`spell_design::EditSpell`), where Replace swaps
//! it; Remove asks first, and Remove in its question asks the server; Keep
//! or a press outside leaves it. Each is asked at once (`SpellbookAsk`), and
//! the list follows the sheet the server sends back.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, SpellbookAsk};
use shared::spell::SpellKey;

use super::{FORM, SpellbookTab};
use crate::connection::ToServer;
use crate::craft_panel::{BookPress, book_press};
use crate::dom::UiEvent;
use crate::spell_design::EditSpell;

pub(in crate::abilities) fn answer_spellbook(
    mut events: MessageReader<UiEvent>,
    mut tab: ResMut<SpellbookTab>,
    mut to_server: MessageWriter<ToServer>,
    mut edit: MessageWriter<EditSpell>,
) {
    let mut ask = |ask: SpellbookAsk| {
        to_server.write(ToServer(ClientMessage::Spellbook(ask)));
    };
    for event in events.read() {
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| tab.listed.get(at).map(|(kept, _)| kept.clone());
        match press {
            BookPress::Favourite(at) => {
                if let Some(kept) = row(at) {
                    let favourite = !kept.favourite;
                    let spell = kept.spell;
                    ask(SpellbookAsk::Favourite { spell, favourite });
                }
            }
            BookPress::Load(at) => {
                if let Some(kept) = row(at) {
                    edit.write(EditSpell(kept));
                }
            }
            BookPress::Remove(at) => tab.asking = row(at).map(|kept| kept.spell),
            BookPress::ReallyRemove => {
                if let Some(spell) = tab.asking.take() {
                    ask(SpellbookAsk::Remove { spell });
                }
            }
            BookPress::Keep => tab.asking = None,
            // Scribe (companions' home PR 6), greyed by `scribe.rs` when it can't.
            BookPress::Open(at) => {
                if let Some(kept) = row(at) {
                    let spell = SpellKey::of(&kept.spell);
                    ask(SpellbookAsk::Scribe { spell });
                }
            }
        }
    }
}
