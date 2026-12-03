//! What the player does on the Patterns tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Smithing); the star marks a favourite or not; Use puts the pattern
//! on the Smithing tab (with its blank's shaping steps when the row is
//! empty) and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};
use shared::smithing::Blank;

use super::super::bench::Bench;
use super::{FORM, Patterns, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::smithing) fn answer_patterns(
    mut events: MessageReader<UiEvent>,
    mut patterns: ResMut<Patterns>,
    mut bench: ResMut<Bench>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "smithing") {
            if tab != patterns.tab {
                patterns.tab = tab;
            }
            continue;
        }
        let patterns = &mut *patterns;
        match draft_press(event, FORM, &mut patterns.writer) {
            Some(DraftPress::Changed) => {
                show_draft_writer(&mut dom, FORM, &mut patterns.writer, &kinds());
                continue;
            }
            Some(DraftPress::Write) => {
                if let Some(ClientMessage::Recipe(written)) =
                    write_ask(Craft::Smithing, &patterns.writer)
                {
                    ask(written);
                    patterns.writer.name.clear();
                    show_draft_writer(&mut dom, FORM, &mut patterns.writer, &kinds());
                }
                continue;
            }
            None => {}
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| patterns.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Draft { draft, name, .. })) = row(at) {
                    use_pattern(&mut bench, draft, name);
                    patterns.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => patterns.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = patterns.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => patterns.asking = None,
        }
    }
}

/// Puts a pattern on the bench; with no steps yet, the steps shaping its
/// blank from an ingot too.
pub(in crate::smithing) fn use_pattern(
    bench: &mut Bench,
    draft: shared::craft::Draft,
    name: String,
) {
    if bench.steps.is_empty()
        && let Some(blank) = Blank::for_draft(&draft)
    {
        for &step in blank.route().shape {
            let end = bench.steps.len();
            bench.insert(end, step);
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}
