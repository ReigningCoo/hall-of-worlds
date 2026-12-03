//! What the player does on the Templates tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Leatherwork); the star marks a favourite or not; Use puts the template
//! on the Work tab (with the tools it is made with when the row is empty)
//! and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::leatherwork::Product;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};

use super::super::bench::{Bench, Step};
use super::{FORM, Templates, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::leatherwork) fn answer_templates(
    mut events: MessageReader<UiEvent>,
    mut templates: ResMut<Templates>,
    mut bench: ResMut<Bench>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "leatherwork") {
            if tab != templates.tab {
                templates.tab = tab;
            }
            continue;
        }
        let templates = &mut *templates;
        match draft_press(event, FORM, &mut templates.writer) {
            Some(DraftPress::Changed) => {
                show_draft_writer(&mut dom, FORM, &mut templates.writer, &kinds());
                continue;
            }
            Some(DraftPress::Write) => {
                if let Some(ClientMessage::Recipe(written)) =
                    write_ask(Craft::Leatherwork, &templates.writer)
                {
                    ask(written);
                    templates.writer.name.clear();
                    show_draft_writer(&mut dom, FORM, &mut templates.writer, &kinds());
                }
                continue;
            }
            None => {}
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| templates.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Draft { draft, name, .. })) = row(at) {
                    use_template(&mut bench, draft, name);
                    templates.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => templates.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = templates.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => templates.asking = None,
        }
    }
}

/// Puts a template on the bench; with no steps yet, the tools it is made
/// with too, in order.
pub(in crate::leatherwork) fn use_template(
    bench: &mut Bench,
    draft: shared::craft::Draft,
    name: String,
) {
    if bench.steps.is_empty()
        && let Some(product) = Product::of(draft.kind, draft.request.construction)
    {
        for &tool in product.tools {
            let end = bench.steps.len();
            bench.insert(end, Step::Tool(tool));
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}
