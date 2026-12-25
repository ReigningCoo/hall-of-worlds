//! Writing a draft on a designs tab (crafting foundations PR 3, owner
//! 2026-12-01: options belong to tools, the design is a draft kept like a
//! recipe; anyone may draft anything, skill counts on use): the kind, a
//! dropdown for each option it takes (`item_form::choices`, each narrowing
//! the next, as Give Item's), its size when it comes in sizes, the Name box
//! and Write (`craft_designs!`). Each craft's panel keeps a `DraftWriter`,
//! passes its kinds, and sends `write_ask`'s ask when Write is pressed.

use shared::craft::{Draft, OptionTable};
use shared::creature::Size;
use shared::item::ItemKind;
use shared::item_form::{Field, RollRequest, fields};
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, MOST_NAME_CHARS, fitting_name};

use super::draft_extras::{extra_press, show_extras};
use super::extra_options::ExtraOption;
use super::field_options::{self, is_extra};
use super::garment_options;
use super::letting_go::{kept_to, let_go};
use super::option_asking::asking;
use super::option_value::{FIELDS, OptionValue, any, asked, ui_name, values, words};
use crate::dom::{Dom, UiEvent, UiValue};

/// A draft being written, and what its dropdowns offer now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DraftWriter {
    pub kind: Option<ItemKind>,
    pub size: Option<Size>,
    pub request: RollRequest,
    /// What is typed in the Name box (empty: the automatic name).
    pub name: String,
    /// The values a craft keeps its dropdowns to (Pottery's clay bodies and
    /// clay vessels): an option offering any of these offers only them;
    /// empty, everything.
    pub only: Vec<OptionValue>,
    /// Which of the craft's tools decides which option: those in it get
    /// their dropdowns (`field_options.rs`).
    pub table: Option<OptionTable>,
    /// The kinds offered, as last shown.
    kinds: Vec<ItemKind>,
    /// Each option's values offered, as last shown.
    offered: Vec<(Field, Vec<OptionValue>)>,
    /// The extra dropdowns' options, as last shown (`draft_extras.rs`).
    extras: Vec<ExtraOption>,
}

/// What a change on the writer did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftPress {
    /// A dropdown or the Name box changed: show it again.
    Changed,
    /// Write was pressed.
    Write,
}

impl DraftWriter {
    /// The draft as it stands, asking only for what its kind takes.
    pub fn draft(&self) -> Option<Draft> {
        let kind = self.kind?;
        let size = self.size.filter(|_| kind.comes_in_sizes());
        Some(Draft::new(kind, size, self.request))
    }

    /// Forgets what its dropdowns were last given, for a new panel's
    /// writer: call it once the new one's markup is built, before showing.
    pub fn forget_shown(&mut self) {
        self.kinds.clear();
        self.offered.clear();
        self.extras.clear();
    }

    /// The name it is written under: the Name box's, else the automatic one.
    pub fn name_to_write(&self) -> Option<String> {
        let automatic = self.draft().map(|draft| automatic_name(&draft))?;
        fitting_name(&self.name).or_else(|| fitting_name(&automatic))
    }
}

/// The automatic name: its material and kind ("Iron Longsword"), or the
/// kind alone.
pub fn automatic_name(draft: &Draft) -> String {
    let kind = draft.kind.def().name;
    let name = match draft.request.material {
        Some(material) => format!("{} {kind}", material.name()),
        None => kind.to_owned(),
    };
    name.chars().take(MOST_NAME_CHARS).collect()
}

/// Shows the writer in `form` for `kinds` (the craft's, in its order): the
/// kind, its size, the options it takes each narrowed by the others (an
/// option no longer possible let go, rolled again), the Name box's
/// automatic name and Write greyed with no draft.
pub fn show_draft_writer(dom: &mut Dom, form: &str, writer: &mut DraftWriter, kinds: &[ItemKind]) {
    let id = |name: &str| format!("{form}/{name}");
    if writer.kind.is_none_or(|kind| !kinds.contains(&kind)) {
        writer.kind = kinds.first().copied();
    }
    if writer.kinds != kinds {
        let names = kinds.iter().map(|kind| kind.def().name.to_owned());
        dom.set_options(
            &id("draft_kind"),
            names.enumerate().map(|(at, n)| (at.to_string(), n)),
        );
        let sizes = Size::ALL.iter().map(|size| size.name().to_owned());
        let all = std::iter::once("Whoever wears it".to_owned()).chain(sizes);
        dom.set_options(
            &id("draft_size"),
            all.enumerate().map(|(at, n)| (at.to_string(), n)),
        );
        writer.kinds = kinds.to_vec();
        writer.offered.clear();
    }
    let at = writer
        .kind
        .and_then(|kind| kinds.iter().position(|&k| k == kind));
    dom.set(&id("draft_kind"), "value", &at.unwrap_or(0).to_string());
    let sized = writer.kind.is_some_and(ItemKind::comes_in_sizes);
    dom.set_flag(&id("draft_size"), "hidden", !sized);
    let size_at = writer
        .size
        .and_then(|size| Size::ALL.iter().position(|&s| s == size));
    dom.set(
        &id("draft_size"),
        "value",
        &size_at.map_or(0, |at| at + 1).to_string(),
    );
    show_options(dom, form, writer);
    let automatic = writer.draft().map(|draft| automatic_name(&draft));
    dom.set(&id("name_box"), "value", &writer.name);
    dom.set(
        &id("name_box"),
        "placeholder",
        automatic.as_deref().unwrap_or(""),
    );
    dom.set_flag(&id("write"), "disabled", writer.name_to_write().is_none());
}

/// Each option's dropdown: shown when the kind takes it, listing what it
/// can be given the others, "Any ..." first.
fn show_options(dom: &mut Dom, form: &str, writer: &mut DraftWriter) {
    let takes = writer.kind.map_or(&[][..], fields);
    if let Some(draft) = writer.draft() {
        writer.request = draft.request;
    }
    let table = writer.table.as_ref();
    let found = writer.kind.map(|kind| {
        field_options::drop_unoffered(kind, &mut writer.request, table);
        let_go(kind, &mut writer.request, &writer.only)
    });
    for field in FIELDS.into_iter().filter(|&field| !is_extra(field)) {
        let id = format!("{form}/draft_{}", ui_name(field));
        let shown = takes.contains(&field);
        dom.set_flag(&id, "hidden", !shown);
        let now = match (&found, shown) {
            (Some(found), true) => kept_to(values(field, found), &writer.only),
            _ => Vec::new(),
        };
        let was = writer.offered.iter().find(|(f, _)| *f == field);
        if was.is_none_or(|(_, values)| *values != now) {
            let names = now.iter().map(|&value| words(value));
            let all = std::iter::once(any(field).to_owned()).chain(names);
            dom.set_options(&id, all.enumerate().map(|(at, n)| (at.to_string(), n)));
            writer.offered.retain(|(f, _)| *f != field);
            writer.offered.push((field, now.clone()));
        }
        let selected = asked(&writer.request, field)
            .and_then(|chosen| now.iter().position(|&value| value == chosen))
            .map_or(0, |at| at + 1);
        dom.set(&id, "value", &selected.to_string());
    }
    let extras = match (writer.kind, &found) {
        (Some(kind), Some(found)) => {
            let request = &mut writer.request;
            let mut extras = garment_options::options(kind, request);
            let of_form = field_options::options(kind, request, table, found, &writer.only);
            extras.extend(of_form);
            extras
        }
        _ => Vec::new(),
    };
    show_extras(dom, form, extras, &mut writer.extras);
}

/// What this event did on the writer in `form`, if anything.
pub fn draft_press(event: &UiEvent, form: &str, writer: &mut DraftWriter) -> Option<DraftPress> {
    let (of, name) = event.id.parts();
    if of != form {
        return None;
    }
    match (name, &event.value) {
        ("write", UiValue::Pressed) => return Some(DraftPress::Write),
        ("name_box", UiValue::Text(text)) => writer.name.clone_from(text),
        ("draft_kind", UiValue::Choice { index, .. }) => {
            writer.kind = writer.kinds.get(*index).copied();
        }
        ("draft_size", UiValue::Choice { index, .. }) => {
            writer.size = index
                .checked_sub(1)
                .and_then(|at| Size::ALL.get(at).copied());
        }
        (name, UiValue::Choice { index, .. }) if name.starts_with("draft_extra_") => {
            writer.request = extra_press(name, *index, &writer.extras, writer.request)?;
        }
        (name, UiValue::Choice { index, .. }) => {
            let field = FIELDS
                .into_iter()
                .find(|&f| name == format!("draft_{}", ui_name(f)))?;
            let offered = writer.offered.iter().find(|(f, _)| *f == field)?;
            writer.request = match index.checked_sub(1).and_then(|at| offered.1.get(at)) {
                Some(&value) => asking(writer.request, value),
                None => writer.request.without(field),
            };
        }
        _ => return None,
    }
    Some(DraftPress::Changed)
}

/// The message writing the writer's draft into the book for `craft`, if it
/// has a draft and a name may be given it.
pub fn write_ask(craft: Craft, writer: &DraftWriter) -> Option<ClientMessage> {
    let ask = RecipeAsk::WriteDraft {
        craft,
        draft: writer.draft()?,
        name: writer.name_to_write()?,
    };
    Some(ClientMessage::Recipe(ask))
}

#[cfg(test)]
mod tests;
