use shared::id::Id;
use shared::lang::Language;
use shared::recipe::new_item;

use super::*;

fn scroll() -> Item {
    new_item(RecipeForm::cooking("pancakes"), 1, Id::for_test(1), None)
}

#[test]
fn a_scroll_not_in_the_book_is_not_known_and_says_how_to_learn_it() {
    let lang = Lang::new(Language::English);
    let lines = knowledge_lines(&scroll(), &Sheet::default(), &lang);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "Not known");
}

#[test]
fn a_scroll_in_the_book_is_known() {
    let lang = Lang::new(Language::English);
    let mut sheet = Sheet::default();
    sheet.book.learn(&RecipeForm::cooking("pancakes"), true);
    let lines = knowledge_lines(&scroll(), &sheet, &lang);
    assert_eq!(lines, vec!["Known".to_owned()]);
}

#[test]
fn what_teaches_nothing_says_nothing() {
    let lang = Lang::new(Language::English);
    let flour = Item::new(Id::for_test(2), shared::item::ItemKind::Flour);
    assert!(knowledge_lines(&flour, &Sheet::default(), &lang).is_empty());
}
