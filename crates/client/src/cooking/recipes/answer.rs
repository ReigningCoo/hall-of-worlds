//! What the player does on the Recipes tab: choosing a tab; the star marks a
//! favourite or not (`RecipeAsk::Favourite`, the list following the sheet
//! the server sends back); Read opens the reading panel on the recipe; Make
//! lays it on the bench, filled from what is carried (`Bench::load`), and
//! goes back to the Cook tab, where the player presses Start; Remove asks
//! first, and Remove in the question asks the server (`RecipeAsk::Remove`),
//! Keep or a press outside leaves it.

use bevy::prelude::*;
use shared::protocol::{ClientMessage, RecipeAsk};

use super::super::ReadRecipe;
use super::super::bench::Bench;
use super::super::kitchen::Kitchens;
use super::super::reading::Shown;
use super::{FORM, Recipes};
use crate::connection::ToServer;
use crate::craft_panel::{BookPress, DESIGN, book_press, chosen_tab};
use crate::dom::UiEvent;
use crate::inventory::Carried;

pub(in crate::cooking) fn answer_recipes(
    mut events: MessageReader<UiEvent>,
    mut recipes: ResMut<Recipes>,
    mut bench: ResMut<Bench>,
    (carried, kitchens): (Res<Carried>, Res<Kitchens>),
    mut read: MessageWriter<ReadRecipe>,
    mut to_server: MessageWriter<ToServer>,
) {
    let mut ask = |ask: RecipeAsk| {
        to_server.write(ToServer(ClientMessage::Recipe(ask)));
    };
    for event in events.read() {
        if let Some(tab) = chosen_tab(event, "cooking") {
            if tab != recipes.tab {
                recipes.tab = tab;
            }
            continue;
        }
        let Some(press) = book_press(event, FORM) else {
            continue;
        };
        let row = |at: usize| recipes.listed.get(at).cloned();
        match press {
            BookPress::Favourite(at) => {
                if let Some(entry) = row(at) {
                    let favourite = !entry.favourite();
                    ask(RecipeAsk::Favourite { entry, favourite });
                }
            }
            BookPress::Open(at) => {
                if let Some(entry) = row(at) {
                    read.write(ReadRecipe(entry));
                }
            }
            BookPress::Load(at) if !bench.is_running() => {
                if let Some(shown) = row(at).as_ref().and_then(Shown::of) {
                    bench.load(&shown.recipe, &carried.0, &kitchens.0);
                    recipes.tab = DESIGN;
                }
            }
            BookPress::Load(_) => {}
            BookPress::Remove(at) => recipes.asking = row(at),
            BookPress::ReallyRemove => {
                if let Some(entry) = recipes.asking.take() {
                    ask(RecipeAsk::Remove(entry));
                }
            }
            BookPress::Keep => recipes.asking = None,
        }
    }
}
