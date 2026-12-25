use super::*;

const EGG: &str = "${kind:egg}";

fn typed_into(before: &str, typed: &str, caret: usize) -> Edited {
    let before = Edited::at_end(before, true);
    after_typing(&before, typed, caret, Rules::default())
}

/// The box's writing once `told` has been asked for what was typed.
fn taken(told: &mut Told, entity: Entity, says: &str, input: &str) -> String {
    let mut edited = Edited::at_end(says, true);
    let typed = |current: &str| {
        let changed = input != current;
        changed.then(|| (input.to_owned(), input.chars().count()))
    };
    told.take(entity, &mut edited, Rules::default(), typed);
    edited.text
}

#[test]
fn an_older_boxs_writing_is_never_taken_for_typing() {
    let first = Entity::from_raw_u32(1).expect("an entity");
    let second = Entity::from_raw_u32(2).expect("an entity");
    let mut told = Told::default();
    // Told nothing yet.
    assert_eq!(taken(&mut told, first, "", "hello"), "");
    told.tell(first, &Edited::at_end("", true));
    assert_eq!(taken(&mut told, first, "", "hello"), "hello");
    told.tell(first, &Edited::at_end("hello", true));
    // Sent, and so emptied by its owner; or something dropped in it.
    assert_eq!(taken(&mut told, first, "", "hello"), "");
    let dropped = format!("hello{EGG}");
    assert_eq!(taken(&mut told, first, &dropped, "hello"), dropped);
    // Another box gets the keyboard, or the same one again.
    assert_eq!(taken(&mut told, second, "name", "hello"), "name");
    told.forget();
    assert_eq!(taken(&mut told, first, "hello", "old"), "hello");
}

#[test]
fn typing_goes_where_the_caret_was() {
    let edited = typed_into("helo", "hello", 4);
    assert_eq!((edited.text.as_str(), edited.caret), ("hello", 4));
    let edited = typed_into("hello", "hell", 4);
    assert_eq!((edited.text.as_str(), edited.caret), ("hell", 4));
    let edited = typed_into("one two", "one three", 9);
    assert_eq!((edited.text.as_str(), edited.caret), ("one three", 9));
    let edited = typed_into("aé", "aéé", 2);
    assert_eq!((edited.text.as_str(), edited.caret), ("aéé", 2));
}

#[test]
fn a_full_box_refuses_typing_and_keeps_its_end() {
    let mut before = Edited::at_end("abcd", false);
    before.limit = Some(4);
    let edited = after_typing(&before, "abxcd", 3, Rules::default());
    assert_eq!((edited.text.as_str(), edited.caret), ("abcd", 2));
}

#[test]
fn a_box_for_digits_keeps_only_those() {
    let rules = Rules {
        digits_only: true,
        ..default()
    };
    let before = Edited::at_end("12", false);
    assert_eq!(after_typing(&before, "1x2", 2, rules).text, "12");
    assert_eq!(after_typing(&before, "132", 2, rules).text, "132");
}

#[test]
fn taking_out_some_of_an_item_takes_it_all() {
    let before = format!("an {EGG}!");
    let backspaced = format!("an {}!", &EGG[..EGG.len() - 1]);
    let edited = typed_into(&before, &backspaced, 3 + EGG.len() - 1);
    assert_eq!((edited.text.as_str(), edited.caret), ("an !", 3));
    let deleted = format!("an {}!", &EGG[1..]);
    assert_eq!(typed_into(&before, &deleted, 3).text, "an !");
}

#[test]
fn nothing_is_written_inside_an_item() {
    let typed = format!("{}x{}", &EGG[..4], &EGG[4..]);
    assert_eq!(typed_into(EGG, &typed, 5).text, format!("{EGG}x"));
}

#[test]
fn an_item_written_over_another_is_whole() {
    let (a, b) = (shared::id::Id::stand_in(1), shared::id::Id::stand_in(2));
    let (a, b) = (
        shared::item_text::item_token(a),
        shared::item_text::item_token(b),
    );
    let edited = typed_into(&a, &b, b.len());
    assert_eq!((edited.text.as_str(), edited.caret), (b.as_str(), 1));
}
