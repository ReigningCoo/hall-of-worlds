//! What the player does on the Plans tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Woodwork); the star marks a favourite or not; Use puts the plan on
//! the Woodwork tab (with the tools it needs as the steps when the row is
//! empty) and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};
use shared::woodwork::Product;

use super::super::bench::Bench;
use super::{FORM, Plans, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::woodwork) fn answer_plans(
    mut events: MessageReader<UiEvent>,
    mut plans: ResMut<Plans>,
    mut bench: ResMut<Bench>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "woodwork") {
            if tab != plans.tab {
                plans.tab = tab;
            }
            continue;
        }
        let plans = &mut *plans;
        match draft_press(event, FORM, &mut plans.writer) {
            Some(DraftPress::Changed) => {
                show_draft_writer(&mut dom, FORM, &mut plans.writer, &kinds());
                continue;
            }
            Some(DraftPress::Write) => {
                if let Some(ClientMessage::Recipe(written)) =
                    write_ask(Craft::Woodwork, &plans.writer)
                {
                    ask(written);
                    plans.writer.name.clear();
                    show_draft_writer(&mut dom, FORM, &mut plans.writer, &kinds());
                }
                continue;
            }
            None => {}
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| plans.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Draft { draft, name, .. })) = row(at) {
                    use_plan(&mut bench, draft, name);
                    plans.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => plans.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = plans.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => plans.asking = None,
        }
    }
}

/// Puts a plan on the bench; with no steps yet, the tools it needs too.
pub(in crate::woodwork) fn use_plan(bench: &mut Bench, draft: shared::craft::Draft, name: String) {
    if bench.steps.is_empty()
        && let Some(product) =
            (Product::of(draft.kind)).or_else(|| Product::for_making(draft.kind, true))
    {
        for &tool in product.tools {
            let end = bench.steps.len();
            bench.insert(end, tool);
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}
