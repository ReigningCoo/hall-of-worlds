use super::*;
use crate::alchemy::{Formula, FormulaStep};
use crate::cooking::{DishName, Recipe, RecipeInput, RecipeStep, Tool};

/// A cooking process told apart from others by its water.
fn cooked(ml: u32, favourite: bool) -> Own {
    let step = RecipeStep {
        tool: Tool::Bowl,
        column: 0,
        row: 0,
        height: 1,
        inputs: vec![RecipeInput::Water { ml }],
    };
    Own::Cooking {
        recipe: Recipe {
            rows: 1,
            sources: Vec::new(),
            steps: vec![step],
        },
        name: DishName::Real("naan".to_owned()),
        favourite,
    }
}

fn favourites(book: &RecipeBook) -> usize {
    book.iter().filter(|entry| entry.favourite()).count()
}

#[test]
fn a_shelf_takes_so_many_favourites() {
    let mut book = RecipeBook::default();
    for ml in 1..=MOST_FAVOURITES as u32 {
        book.remember(cooked(ml, false));
        let marked = book.set_favourite(&Entry::Own(cooked(ml, false)), true);
        assert!(marked.is_ok_and(Entry::favourite));
    }
    let one_more = Entry::Own(cooked(5000, false));
    let missing = book.set_favourite(&one_more, true).unwrap_err();
    assert_eq!(missing, FavouriteRefused::NotThere);
    book.remember(cooked(5000, false));
    let full = book.set_favourite(&one_more, true).unwrap_err();
    assert_eq!(full, FavouriteRefused::Full);
    // Marking one marked already is fine, and taking a mark off makes room.
    let first = Entry::Own(cooked(1, false));
    assert!(book.set_favourite(&first, true).is_ok());
    assert!(book.set_favourite(&first, false).is_ok());
    assert!(book.set_favourite(&one_more, true).is_ok());
    assert_eq!(favourites(&book), MOST_FAVOURITES);
}

#[test]
fn a_loaded_book_is_held_to_the_limits() {
    let mut own: Vec<Own> = (0..300).map(|ml| cooked(ml + 1, true)).collect();
    let long = FormulaStep::Pelican;
    own.push(Own::Alchemy {
        formula: Formula {
            source: None,
            steps: vec![long; 1000],
        },
        name: "Long".to_owned(),
        favourite: true,
    });
    let mut book = RecipeBook(own.into_iter().map(Entry::Own).collect());
    book.tidy();
    assert_eq!(favourites(&book), MOST_FAVOURITES);
    assert_eq!(book.len(), MOST_FAVOURITES + MOST_OWN, "the rest as others");
    let tidied = book.clone();
    book.tidy();
    assert_eq!(book, tidied, "nothing more to do");
}
