use super::*;
use shared::alchemy::{Formula, FormulaStep};
use shared::recipe::{Entry, Own};

#[test]
fn a_recipe_written_or_marked_is_put_in_the_book() {
    let own = Own::Alchemy {
        formula: Formula {
            source: None,
            steps: vec![FormulaStep::Pelican],
        },
        name: "Circled".to_owned(),
        favourite: false,
    };
    let mut book = RecipeBook::default();
    take_in(&mut book, &RecipeNews::Written(own.clone()));
    assert_eq!(book.len(), 1);
    let mut marked = book.clone();
    let entry = marked.set_favourite(&Entry::Own(own.clone()), true);
    let news = RecipeNews::Marked(entry.unwrap().clone());
    take_in(&mut book, &news);
    assert_eq!(book, marked);
    // Written again, it keeps its mark.
    take_in(&mut book, &RecipeNews::Written(own));
    assert_eq!(book, marked);
}
