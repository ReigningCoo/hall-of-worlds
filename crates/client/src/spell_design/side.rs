//! The Design tab's own words and buttons: the Name box (empty for the
//! automatic name, shown in grey), what it costs, what is wrong or why it
//! can't be kept; Save (a new spell in the book), Replace (shown while the
//! design was loaded from the book by Edit: the edited spell swapped for it,
//! keeping its slots on the action bar) and Clear. Every figure is
//! `shared::spell`'s, as the server checks it (`Spellbook::store` and
//! `replace` on the client's own copy).

use bevy::prelude::*;
use shared::protocol::{ClientMessage, SpellbookAsk};
use shared::sheet::Sheet;
use shared::spell::{BookRefusal, auto_name, spell_cost};

use super::draft::Draft;
use super::markup::WORDS;
use super::words::{cost_words, problem_words};
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::connection::ToServer;
use crate::craft_panel::show_name_box;
use crate::dom::{Dom, UiEvent, UiValue};

/// Where the form's ids are.
const FORM: &str = "spell_design";

/// A refusal in the player's words.
pub(super) fn refusal_words(why: BookRefusal) -> String {
    match why {
        BookRefusal::Design(error) => problem_words(error),
        BookRefusal::Known => "This spell is in your spellbook.".to_owned(),
        BookRefusal::Full => "Your spellbook is full: remove a spell first.".to_owned(),
        BookRefusal::BadName => "That name can't be used.".to_owned(),
        BookRefusal::NotInBook => String::new(),
    }
}

/// Whether the design could be saved as a new spell now, else why not.
pub(super) fn can_store(draft: &Draft, sheet: &Sheet) -> Result<(), String> {
    if draft.filters_stranded() {
        return Err("Self, Friend and Enemy need a where in the first step.".to_owned());
    }
    let mut book = sheet.spellbook.clone();
    let name = draft.own_name();
    (book.store(draft.spell(), name.as_deref(), Some(&sheet.skills))).map_err(refusal_words)
}

/// The spell Replace would swap the design for, if it is still in the book.
fn edited<'a>(draft: &'a Draft, sheet: &Sheet) -> Option<&'a shared::spell::Spell> {
    (draft.editing.as_ref()).filter(|old| sheet.spellbook.knows(old))
}

/// Whether Replace could be done now, else why not; `None` with nothing
/// loaded by Edit.
fn can_replace(draft: &Draft, sheet: &Sheet) -> Option<Result<(), String>> {
    let old = edited(draft, sheet)?;
    if draft.filters_stranded() {
        return Some(Err(String::new()));
    }
    let mut book = sheet.spellbook.clone();
    let (spell, name) = (draft.spell(), draft.own_name());
    let done = book.replace(old, spell, name.as_deref(), Some(&sheet.skills));
    Some(done.map_err(refusal_words))
}

/// Save, Replace, the Name box and Clear.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    mut draft: ResMut<Draft>,
    sheet: Res<CharacterSheet>,
    mut to_server: MessageWriter<ToServer>,
) {
    let mut ask = |ask: SpellbookAsk| {
        to_server.write(ToServer(ClientMessage::Spellbook(ask)));
    };
    for event in events.read() {
        let (FORM, name) = event.id.parts() else {
            continue;
        };
        match (name, &event.value) {
            ("name_box", UiValue::Text(text)) => draft.name.clone_from(text),
            ("save", UiValue::Pressed) if can_store(&draft, &sheet.0).is_ok() => {
                let (spell, name) = (draft.spell(), draft.own_name());
                ask(SpellbookAsk::Store { spell, name });
            }
            ("replace", UiValue::Pressed) => {
                let Some(Ok(())) = can_replace(&draft, &sheet.0) else {
                    continue;
                };
                let Some(old) = draft.editing.clone() else {
                    continue;
                };
                let (spell, name) = (draft.spell(), draft.own_name());
                // What Replace swaps from now on.
                draft.editing = Some(spell.clone());
                ask(SpellbookAsk::Replace { old, spell, name });
            }
            ("clear", UiValue::Pressed) => draft.clear(),
            _ => {}
        }
    }
}

/// Says what the design costs and whether it can be saved, whenever it, the
/// skills, the book or the words change; the Name box only when the panel
/// put a name in it.
pub(super) fn show_side(
    draft: Res<Draft>,
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
    mut dom: Dom,
    mut shown: Local<Option<(Entity, u32)>>,
) {
    let Some(document) = draft.document else {
        *shown = None;
        return;
    };
    let fresh = shown.is_none_or(|(drawn, _)| drawn != document);
    if !(fresh || draft.is_changed() || sheet.is_changed() || wording.is_changed()) {
        return;
    }
    let id = |name: &str| format!("{FORM}/{name}");
    let skills = &sheet.0.skills;
    dom.set_text(&id("words"), WORDS);
    let spell = draft.spell();
    let automatic = match spell.steps.is_empty() {
        true => String::new(),
        false => auto_name(&spell, &wording.0),
    };
    if fresh || shown.is_none_or(|(_, set)| set != draft.name_set) {
        show_name_box(&mut dom, FORM, &draft.name, &automatic);
    } else {
        // Left as typed: only the grey automatic name follows the design.
        dom.set(&id("name_box"), "placeholder", &automatic);
    }
    let total = spell_cost(&spell, Some(skills)).shown();
    dom.set_text(&id("cost"), cost_words(&spell, skills, total));
    let store = can_store(&draft, &sheet.0);
    let replace = can_replace(&draft, &sheet.0);
    let problem = match (&store, &replace) {
        (Ok(()), _) | (_, Some(Ok(()))) => "Ready to save.".to_owned(),
        (Err(why), _) => why.clone(),
    };
    dom.set_text(&id("problem"), problem);
    dom.set_flag(&id("save"), "disabled", store.is_err());
    dom.set_flag(&id("replace"), "hidden", replace.is_none());
    dom.set_flag(&id("replace"), "disabled", !matches!(replace, Some(Ok(()))));
    dom.set_flag(&id("clear"), "disabled", draft.steps.is_empty());
    *shown = Some((document, draft.name_set));
}
