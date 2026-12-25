//! Showing the Recipes tab: the book's form put in the panel's `book_page`,
//! which page is shown, the question while a removal is asked about, and
//! the list again whenever the book, the Cooking skill or whether a run is
//! under way changes (`craft_panel::show_book`), cooking's recipes only
//! (Alchemy's are the Codex's): each row the dish's
//! picture, its name (an own recipe's in ink), where it is from or "Your
//! recipe", and the beyond-skill note; Make greyed while a run is under way.

use bevy::prelude::*;
use shared::cooking::CookingSkills;
use shared::lang::{Args, Lang};
use shared::recipe::{Craft, Entry};

use super::super::bench::Bench;
use super::super::beyond::beyond_words;
use super::super::reading::Shown;
use super::markup::RECIPE_BOOK;
use super::picture::keep_picture;
use super::{FORM, Recipes, RecipesPage, TABS};
use crate::character::CharacterSheet;
use crate::common::{KnownItems, Wording};
use crate::craft_panel::{BookRow, show_asking, show_book, show_tab};
use crate::dom::{Dom, document_in};

/// Puts the book's form in each new Cooking panel's `book_page`.
pub(in crate::cooking) fn spawn_book(
    pages: Query<Entity, Added<RecipesPage>>,
    mut recipes: ResMut<Recipes>,
    mut commands: Commands,
) {
    for page in &pages {
        recipes.book = Some(commands.spawn(document_in(&RECIPE_BOOK, page)).id());
    }
}

pub(in crate::cooking) fn show_recipes(
    bench: Res<Bench>,
    mut recipes: ResMut<Recipes>,
    (sheet, wording): (Res<CharacterSheet>, Res<Wording>),
    mut known: ResMut<KnownItems>,
    entities: Query<()>,
    mut dom: Dom,
) {
    let Some(document) = bench.document else {
        return;
    };
    if recipes.document != Some(document) {
        // A panel just opened: on its Cook tab, the list drawn afresh.
        recipes.document = Some(document);
        recipes.tab = 0;
        recipes.asking = None;
        recipes.drawn_for = None;
        recipes.listed.clear();
    }
    if recipes.is_changed() {
        show_tab(&mut dom, "cooking", TABS, recipes.tab);
        show_asking(&mut dom, FORM, question(recipes.asking.as_ref()).as_deref());
    }
    let Some(book_form) = recipes.book.filter(|book| entities.contains(*book)) else {
        return;
    };
    // Drawn already, and nothing the list goes by has changed since.
    let drawn = (recipes.drawn_for).is_some_and(|(form, ..)| form == book_form);
    let changed = recipes.is_changed() || bench.is_changed() || sheet.is_changed();
    if drawn && !changed {
        return;
    }
    let skills = CookingSkills::of(&sheet.0.skills);
    let cooking = |entry: &&Entry| entry.craft() == Craft::Cooking;
    let book: Vec<Entry> = sheet.0.book.listed().filter(cooking).cloned().collect();
    let now = Some((book_form, skills.cooking_percent(), bench.is_running()));
    if recipes.listed == book && recipes.drawn_for == now {
        return;
    }
    recipes.drawn_for = now;
    let rows: Vec<BookRow> = (book.iter().enumerate())
        .map(|(at, entry)| row(&mut known, (at, entry), skills, &wording.0))
        .collect();
    show_book(&mut dom, FORM, &rows);
    for at in 0..rows.len() {
        let make = format!("{FORM}/load.{at}");
        dom.set_flag(&make, "disabled", bench.is_running());
    }
    recipes.listed = book;
}

/// One row: the dish's picture, its name, where it is from, the
/// beyond-skill note.
fn row(
    known: &mut KnownItems,
    (at, entry): (usize, &Entry),
    skills: CookingSkills,
    lang: &Lang,
) -> BookRow {
    let favourite = entry.favourite();
    let Some(shown) = Shown::of(entry) else {
        let name = "A recipe of another craft".to_owned();
        return BookRow {
            name,
            favourite,
            ..BookRow::default()
        };
    };
    let own = shown.cuisine.is_none();
    let about = match &shown.cuisine {
        Some(cuisine) => {
            let args = Args::new().text("cuisine", cuisine.clone());
            render(lang, "recipe-cuisine", &args)
        }
        None => render(lang, "recipe-own", &Args::new()),
    };
    BookRow {
        picture: keep_picture(known, at, entry),
        name: shown.dish,
        about,
        hand: own,
        warning: beyond_words(shown.recipe.halves(), skills, lang),
        favourite,
    }
}

/// Remove's question about `asking`, if a removal is asked about.
fn question(asking: Option<&Entry>) -> Option<String> {
    let entry = asking?;
    let dish = Shown::of(entry).map_or_else(|| "this recipe".to_owned(), |shown| shown.dish);
    Some(match entry {
        Entry::Learnt { scroll: true, .. } => {
            format!("Remove the recipe for {dish} from your book? You get its scroll back.")
        }
        Entry::Learnt { .. } => format!("Remove the recipe for {dish} from your book?"),
        Entry::Own(_) => {
            format!("Remove your own recipe for {dish}? It comes back only if you cook it again.")
        }
    })
}

fn render(lang: &Lang, id: &str, args: &Args) -> String {
    lang.render(id, args).unwrap_or_else(|error| error.text)
}
