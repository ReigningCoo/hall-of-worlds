//! What the player does on the Designs tab: choosing a tab; the writer's
//! dropdowns and Name box (shown again), and Write (`RecipeAsk::WriteDraft`
//! for Jewellery); the star marks a favourite or not; Use puts the design
//! on the Make tab (with the tools it is made with when the rows are empty)
//! and goes back to it; Remove asks first, and Remove in the
//! question asks the server, Keep leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Craft, Entry, Own};

use shared::item::ItemKind;
use shared::jewellery::{Row, Tool};

use super::super::bench::Bench;
use super::{Designs, FORM, kinds};
use crate::connection::ToServer;
use crate::craft_panel::{
    BookPress, DESIGN, DraftPress, book_press, chosen_tab, draft_press, show_draft_writer,
    write_ask,
};
use crate::dom::{Dom, UiEvent};

pub(in crate::jewellery) fn answer_designs(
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
        if let Some(tab) = chosen_tab(event, "jewellery") {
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
                    write_ask(Craft::Jewellery, &designs.writer)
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

/// Puts a design on the bench; with no steps yet, the tools it is usually
/// made with too: a ring's band cast and shaped, its settings soldered and
/// its stones set; a necklace's chain drawn and linked in the top row, its
/// ornament cast in the bottom, the Blowpipe joining them before the
/// Burnisher.
pub(in crate::jewellery) fn use_design(
    bench: &mut Bench,
    draft: shared::craft::Draft,
    name: String,
) {
    if bench.steps.is_empty() {
        for (row, tool) in usual_steps(draft.kind) {
            let end = bench.drawn_in(*row);
            bench.insert((*row, end), *tool);
        }
        let blowpipe = bench.steps.iter().position(|s| s.tool == Tool::Blowpipe);
        if let (ItemKind::Necklace, Some(join)) = (draft.kind, blowpipe) {
            bench.toggle_join(join);
        }
    }
    bench.draft = Some((draft, name));
    bench.made = None;
}

/// The steps a design is usually made with, laid out by Use on empty rows;
/// a necklace's Blowpipe becomes the join.
fn usual_steps(kind: ItemKind) -> &'static [(Row, Tool)] {
    use Row::{Bottom, Top};
    match kind {
        ItemKind::Ring => &[
            (Top, Tool::Crucible),
            (Top, Tool::Hammer),
            (Top, Tool::Blowpipe),
            (Top, Tool::Burnisher),
        ],
        ItemKind::Necklace => &[
            (Top, Tool::Crucible),
            (Top, Tool::DrawPlate),
            (Top, Tool::Pliers),
            (Bottom, Tool::Crucible),
            (Top, Tool::Blowpipe),
            (Top, Tool::Burnisher),
        ],
        _ => &[],
    }
}
