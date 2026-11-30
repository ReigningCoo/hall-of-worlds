use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality};
use shared::item_form::{ItemOrder, make_item};
use shared::lang::{Lang, Language};
use shared::rng::Seed;

use super::*;

fn made(kind: ItemKind) -> Item {
    make_item(
        &ItemOrder::plain(kind, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(3),
        None,
        &mut || Id::for_test(2),
    )
}

#[test]
fn a_bow_says_its_draw_and_hands() {
    let lang = Lang::new(Language::English);
    let lines = ranged_lines(&made(ItemKind::Bow), &lang);
    assert!(lines[0].starts_with("Draw weight "), "{lines:?}");
    assert!(lines[0].ends_with(" kg"), "{lines:?}");
    assert_eq!(lines.last().map(String::as_str), Some("Two-handed"));
}

#[test]
fn a_crossbow_says_how_it_is_spanned() {
    let lang = Lang::new(Language::English);
    let lines = ranged_lines(&made(ItemKind::Crossbow), &lang);
    assert!(
        lines.iter().any(|line| line.starts_with("Spanned ")),
        "{lines:?}"
    );
}

#[test]
fn a_sling_says_nothing_of_draw_and_a_sword_nothing() {
    let lang = Lang::new(Language::English);
    assert!(ranged_lines(&made(ItemKind::Sling), &lang).is_empty());
    assert!(ranged_lines(&made(ItemKind::Sword), &lang).is_empty());
}

#[test]
fn arrows_say_what_shoots_them_and_tools_what_they_do() {
    let lang = Lang::new(Language::English);
    let lines = ranged_lines(&made(ItemKind::Arrow), &lang);
    assert_eq!(lines, ["Shot from a bow"]);
    let lines = ranged_lines(&made(ItemKind::Windlass), &lang);
    assert_eq!(lines, ["Spans crossbows faster when tied to the belt"]);
}
