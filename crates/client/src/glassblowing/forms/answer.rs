//! What the player does on the Forms tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Glassblowing); the star marks a favourite or not; Use puts the form
//! on the Glassblowing tab (with the tools it is blown with when the row
//! is empty)
//! and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::glassblowing::{Product, Tool};
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};

use super::super::bench::Bench;
use super::{FORM, Forms, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::glassblowing) fn answer_forms(
    mut events: MessageReader<UiEvent>,
    mut forms: ResMut<Forms>,
    mut bench: ResMut<Bench>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "glassblowing") {
            if tab != forms.tab {
                forms.tab = tab;
            }
            continue;
        }
        let forms = &mut *forms;
        match draft_press(event, FORM, &mut forms.writer) {
            Some(DraftPress::Changed) => {
                show_draft_writer(&mut dom, FORM, &mut forms.writer, &kinds());
                continue;
            }
            Some(DraftPress::Write) => {
                if let Some(ClientMessage::Recipe(written)) =
                    write_ask(Craft::Glassblowing, &forms.writer)
                {
                    ask(written);
                    forms.writer.name.clear();
                    show_draft_writer(&mut dom, FORM, &mut forms.writer, &kinds());
                }
                continue;
            }
            None => {}
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| forms.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Draft { draft, name, .. })) = row(at) {
                    use_form(&mut bench, draft, name);
                    forms.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => forms.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = forms.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => forms.asking = None,
        }
    }
}

/// Puts a form on the bench; with no steps yet, the tools it is blown
/// with too, in order: the Blowing Iron, the Jacks, the Pontil if it is
/// finished on one, and the Lehr.
pub(in crate::glassblowing) fn use_form(
    bench: &mut Bench,
    draft: shared::craft::Draft,
    name: String,
) {
    if bench.steps.is_empty()
        && let Some(product) = Product::of(&draft)
    {
        let mut tools = vec![Tool::BlowingIron, Tool::Jacks];
        if product.pontil {
            tools.push(Tool::Pontil);
        }
        tools.push(Tool::Lehr);
        for tool in tools {
            let end = bench.steps.len();
            bench.insert(end, tool);
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}
