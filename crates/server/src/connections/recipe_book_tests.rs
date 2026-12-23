//! The recipe book through a connected client (recipes plan PR 3): a scroll
//! carried or on the ground read in and used up, told back for the client to
//! open; one already known refused and kept; a learnt one removed giving its
//! scroll back; alchemy formulas written in (crafting panels plan PR 6).

use shared::id::Id;
use shared::item::{ItemKind, StackLimits};
use shared::protocol::{ClientMessage, RecipeAsk, RecipeNews, RecipeRefused, ServerMessage};
use shared::recipe::{Entry, RecipeForm, new_item};

use super::tests::TestClient;

/// A client in a castle carrying `count` scrolls of Naan as stack 7.
fn with_scrolls(count: u32) -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let stack = Id::for_test(7);
    let scrolls = new_item(RecipeForm::cooking("naan"), count, stack, None);
    let new_id = &mut shared::id::stand_ins();
    let given = test
        .client
        .inventory
        .give(scrolls, StackLimits::NONE, new_id);
    assert!(given.is_ok());
    (test, stack)
}

fn insert(item: Id) -> ClientMessage {
    ClientMessage::Recipe(RecipeAsk::Insert { item })
}

fn scrolls(test: &TestClient) -> u32 {
    test.client.inventory.count_of(ItemKind::Recipe)
}

fn inserted(answers: &[ServerMessage]) -> Option<&Entry> {
    answers.iter().find_map(|answer| match answer {
        ServerMessage::Recipe(RecipeNews::Inserted(entry)) => Some(entry),
        _ => None,
    })
}

#[test]
fn reading_a_scroll_uses_it_up_and_a_known_one_is_kept() {
    let (mut test, stack) = with_scrolls(2);
    let answers = test.send(&[insert(stack)]);
    let form = RecipeForm::cooking("naan");
    assert!(test.client.sheet.book.knows(&form));
    assert_eq!(scrolls(&test), 1, "one scroll used up");
    let told = inserted(&answers).expect("told to open it");
    assert!(matches!(told, Entry::Learnt { dish, scroll: true, .. } if dish == "naan"));
    let answers = test.send(&[insert(stack)]);
    assert_eq!(scrolls(&test), 1, "known already: kept");
    assert!(inserted(&answers).is_none());
}

#[test]
fn a_scroll_on_the_ground_is_read_where_it_lies() {
    let (mut test, stack) = with_scrolls(1);
    test.send(&[ClientMessage::DropItem { item: stack }]);
    assert_eq!(scrolls(&test), 0, "dropped");
    test.send(&[insert(stack)]);
    assert!(test.client.sheet.book.knows(&RecipeForm::cooking("naan")));
}

#[test]
fn removing_a_learnt_recipe_gives_its_scroll_back() {
    let (mut test, stack) = with_scrolls(1);
    test.send(&[insert(stack)]);
    assert_eq!(scrolls(&test), 0);
    let entry = test.client.sheet.book.iter().next().cloned().unwrap();
    test.send(&[ClientMessage::Recipe(RecipeAsk::Remove(entry.clone()))]);
    assert!(test.client.sheet.book.is_empty());
    assert_eq!(scrolls(&test), 1, "the scroll back");
    test.send(&[ClientMessage::Recipe(RecipeAsk::Remove(entry))]);
    assert_eq!(scrolls(&test), 1, "not in the book: nothing given");
}

#[test]
fn a_recipe_is_marked_a_favourite() {
    let (mut test, stack) = with_scrolls(1);
    test.send(&[insert(stack)]);
    let entry = test.client.sheet.book.iter().next().cloned().unwrap();
    let favourite = |favourite| {
        ClientMessage::Recipe(RecipeAsk::Favourite {
            entry: entry.clone(),
            favourite,
        })
    };
    test.send(&[favourite(true)]);
    assert!(test.client.sheet.book.iter().next().unwrap().favourite());
    test.send(&[favourite(false)]);
    assert!(!test.client.sheet.book.iter().next().unwrap().favourite());
}

/// A formula of a stored Powder through a Cupel, or a Pelican alone.
fn formula(allowed: bool) -> shared::alchemy::Formula {
    use shared::alchemy::{Form, Formula, FormulaStep, Stored};
    let source = Stored {
        form: Form::Powder,
        contents: Default::default(),
    };
    Formula {
        source: allowed.then_some(source),
        steps: vec![FormulaStep::Pelican],
    }
}

fn write(formula: shared::alchemy::Formula, name: &str) -> ClientMessage {
    let name = name.to_owned();
    ClientMessage::Recipe(RecipeAsk::Write { formula, name })
}

#[test]
fn a_formula_the_rules_allow_is_written_under_its_name() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    test.send(&[
        write(formula(false), "Nothing to circulate"),
        write(formula(true), "   "),
        write(formula(true), "  Circled dust "),
    ]);
    let book: Vec<&Entry> = test.client.sheet.book.iter().collect();
    assert_eq!(book.len(), 1, "refused: the rules, then the name");
    assert!(matches!(book[0],
        Entry::Own(shared::recipe::Own::Alchemy { name, .. }) if name == "Circled dust"));
}

#[test]
fn drafts_are_refused_for_crafts_keeping_none() {
    use shared::craft::Draft;
    use shared::recipe::Craft;
    let mut test = TestClient::new();
    test.enter_a_castle();
    let draft = Draft::new(ItemKind::Longsword, None, Default::default());
    let ask = |craft| RecipeAsk::WriteDraft {
        craft,
        draft,
        name: "Plain sword".to_owned(),
    };
    test.send(&[
        ClientMessage::Recipe(ask(Craft::Cooking)),
        ClientMessage::Recipe(ask(Craft::Alchemy)),
    ]);
    assert_eq!(test.client.sheet.book.iter().count(), 0);
}

#[test]
fn woodwork_drafts_are_written() {
    use shared::craft::Draft;
    use shared::recipe::Craft;
    let mut test = TestClient::new();
    test.enter_a_castle();
    let draft = Draft::new(ItemKind::Bow, None, Default::default());
    test.send(&[ClientMessage::Recipe(RecipeAsk::WriteDraft {
        craft: Craft::Woodwork,
        draft,
        name: "Plain bow".to_owned(),
    })]);
    let book: Vec<_> = test.client.sheet.book.iter().collect();
    assert!(matches!(book[..],
        [Entry::Own(shared::recipe::Own::Draft { craft: Craft::Woodwork, name, .. })] if name == "Plain bow"));
}

/// Whether the whole sheet or everything carried was sent.
fn sent_whole(answers: &[ServerMessage]) -> bool {
    let whole = |answer: &ServerMessage| {
        matches!(
            answer,
            ServerMessage::Sheet(_) | ServerMessage::Inventory(_)
        )
    };
    answers.iter().any(whole)
}

fn news(answers: &[ServerMessage]) -> Vec<&RecipeNews> {
    let mut found = Vec::new();
    for answer in answers {
        if let ServerMessage::Recipe(news) = answer {
            found.push(news);
        }
    }
    found
}

#[test]
fn a_mark_or_a_writing_is_answered_with_that_entry_alone() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let answers = test.send(&[write(formula(true), "Circled dust")]);
    assert!(!sent_whole(&answers));
    let [RecipeNews::Written(own)] = news(&answers)[..] else {
        panic!("the formula written: {answers:?}");
    };
    let entry = Entry::Own(own.clone());
    let mark = RecipeAsk::Favourite {
        entry: entry.clone(),
        favourite: true,
    };
    let answers = test.send(&[ClientMessage::Recipe(mark)]);
    assert!(!sent_whole(&answers));
    let [RecipeNews::Marked(marked)] = news(&answers)[..] else {
        panic!("the formula marked: {answers:?}");
    };
    assert!(marked.same(&entry) && marked.favourite());
}

#[test]
fn a_refused_ask_is_answered_with_why() {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let absent = Entry::Learnt {
        craft: shared::recipe::Craft::Cooking,
        dish: "naan".to_owned(),
        scroll: true,
        favourite: false,
    };
    let answers = test.send(&[
        ClientMessage::Recipe(RecipeAsk::Remove(absent.clone())),
        ClientMessage::Recipe(RecipeAsk::Favourite {
            entry: absent,
            favourite: true,
        }),
        write(formula(false), "Nothing to circulate"),
        write(formula(true), "   "),
    ]);
    assert!(!sent_whole(&answers));
    let refused = [
        RecipeRefused::NotInBook,
        RecipeRefused::NotInBook,
        RecipeRefused::Formula,
        RecipeRefused::Name,
    ];
    let expected: Vec<RecipeNews> = refused.map(RecipeNews::Refused).into();
    assert_eq!(news(&answers), expected.iter().collect::<Vec<_>>());
    // A scroll's client took it off its stack: what is carried comes back.
    let answers = test.send(&[insert(Id::for_test(99))]);
    let carried = |answer: &ServerMessage| matches!(answer, ServerMessage::Inventory(_));
    assert!(answers.iter().any(carried));
    let sheet = |answer: &ServerMessage| matches!(answer, ServerMessage::Sheet(_));
    assert!(!answers.iter().any(sheet));
    assert_eq!(
        news(&answers),
        [&RecipeNews::Refused(RecipeRefused::Scroll)]
    );
}
