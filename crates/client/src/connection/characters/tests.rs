use shared::id::Id;

use super::*;

#[test]
fn connecting_again_goes_on_as_who_was_being_played() {
    let [a, b, c] = [1, 2, 3].map(|n| CharacterId(Id::for_test(n)));
    let offered = [a, b];
    for play_for in [PlayFor::Latest, PlayFor::Choose] {
        assert_eq!(at_once(&offered, Some(b), play_for), Some(b));
        // Gone since: the player chooses.
        assert_eq!(at_once(&offered, Some(c), play_for), None);
    }
}

#[test]
fn coming_in_plays_the_latest_only_for_continue() {
    let [a, b] = [1, 2].map(|n| CharacterId(Id::for_test(n)));
    assert_eq!(at_once(&[a, b], None, PlayFor::Latest), Some(a));
    assert_eq!(at_once(&[], None, PlayFor::Latest), None);
    assert_eq!(at_once(&[a, b], None, PlayFor::Choose), None);
}

#[test]
fn only_a_different_character_is_another() {
    let on = |server: &str, n| CurrentCharacter {
        server: server.into(),
        id: Some(CharacterId(Id::for_test(n))),
    };
    let ash = on("here", 1);
    assert!(!is_another(&ash, &ash), "connected again");
    assert!(is_another(&ash, &on("here", 2)));
    assert!(is_another(&ash, &on("there", 1)));
    assert!(!is_another(&CurrentCharacter::default(), &ash), "the first");
}
