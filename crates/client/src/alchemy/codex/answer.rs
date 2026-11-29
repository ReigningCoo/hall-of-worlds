//! What the player does on the Codex tab: choosing a tab; the star marks a
//! favourite or not (`RecipeAsk::Favourite`, the list following the sheet
//! the server sends back); Make lays the formula on the Mix tab, filled from
//! what is carried (`Bench::load`), with its name in the Name box, and goes
//! back to Mix, where the player presses Start; Remove asks first, and
//! Remove in the question asks the server (`RecipeAsk::Remove`), Keep or a
//! press outside leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};
use shared::recipe::{Entry, Own};

use super::super::bench::Bench;
use super::super::write::Writing;
use super::{Codex, FORM};
use crate::connection::ToServer;
use crate::craft_panel::{BookPress, DESIGN, book_press, chosen_tab, show_name_box};
use crate::dom::{Dom, UiEvent};
use crate::inventory::Carried;

pub(in crate::alchemy) fn answer_codex(
    mut events: MessageReader<UiEvent>,
    mut codex: ResMut<Codex>,
    (mut bench, mut writing): (ResMut<Bench>, ResMut<Writing>),
    carried: Res<Carried>,
    mut to_server: MessageWriter<ToServer>,
    mut dom: Dom,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "alchemy") {
            if tab != codex.tab {
                codex.tab = tab;
            }
            continue;
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| codex.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(Entry::Own(Own::Alchemy { formula, name, .. })) = row(at) {
                    bench.load(&formula, &carried.0);
                    show_name_box(&mut dom, "alchemy", &name, "");
                    writing.name.clone_from(&name);
                    writing.written = Some((formula, name));
                    codex.tab = DESIGN;
                }
            }
            BookPress::Open(_) | BookPress::Load(_) => {}
            BookPress::Remove(at) => codex.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = codex.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => codex.asking = None,
        }
    }
}
