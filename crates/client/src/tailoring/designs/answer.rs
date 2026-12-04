//! What the player does on the Designs tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Tailoring); the star marks a favourite or not; Use puts the design
//! on the Tailoring tab (with the tools it is made with when the row is empty)
//! and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};
use shared::tailoring::Product;

use shared::tailoring::Tool;

use super::super::bench::Bench;
use super::{Designs, FORM, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::tailoring) fn answer_designs(
    mut events: MessageReader<UiEvent>,
    mut designs: ResMut<Designs>,
    mut bench: ResMut<Bench>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "tailoring") {
            if tab != designs.tab {
                designs.tab = tab;
            }
            continue;
        }
        let designs = &mut *designs;
        match draft_press(event, FORM, &mut designs.writer) {
            Some(DraftPress::Changed) => {
                show_draft_writer(&mut dom, FORM, &mut designs.writer, &kinds());
                continue;
            }
            Some(DraftPress::Write) => {
                if let Some(ClientMessage::Recipe(written)) =
                    write_ask(Craft::Tailoring, &designs.writer)
                {
                    ask(written);
                    designs.writer.name.clear();
                    show_draft_writer(&mut dom, FORM, &mut designs.writer, &kinds());
                }
                continue;
            }
            None => {}
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| designs.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Draft { draft, name, .. })) = row(at) {
                    use_design(&mut bench, draft, name);
                    designs.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => designs.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = designs.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => designs.asking = None,
        }
    }
}

/// Puts a design on the bench; with no steps yet, the tools it is made
/// with too, in order.
pub(in crate::tailoring) fn use_design(
    bench: &mut Bench,
    draft: shared::craft::Draft,
    name: String,
) {
    if bench.steps.is_empty() && Product::of(draft.kind, draft.request.construction).is_some() {
        for tool in [Tool::Shears, Tool::Needle] {
            let end = bench.steps.len();
            bench.insert(end, tool);
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}
