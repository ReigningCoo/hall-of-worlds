use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality};
use shared::item_form::{ItemOrder, make_item};
use shared::lang::{Lang, Language};
use shared::rng::Seed;

use super::*;

fn made(kind: ItemKind, seed: u64) -> Item {
    make_item(
        &ItemOrder::plain(kind, Quality::Common),
        CreatureKind::Human,
        Id::for_test(1),
        Seed::new(seed),
        None,
        &mut || Id::for_test(2),
    )
}

#[test]
fn a_piece_says_its_figures_and_cover() {
    let lang = Lang::new(Language::English);
    let lines = armour_lines(&made(ItemKind::Gauntlets, 3), &lang);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(lines[0].starts_with("Cut −"), "{}", lines[0]);
    assert!(lines[0].contains("Stab −") && lines[0].contains("Blunt −"));
    assert!(lines[1].starts_with("Covers Hands "), "{}", lines[1]);
    assert!(lines[1].ends_with('%'), "{}", lines[1]);
}

#[test]
fn a_set_made_differently_in_places_says_each() {
    let lang = Lang::new(Language::English);
    let found = (0..40).find_map(|seed| {
        let lines = armour_lines(&made(ItemKind::FullArmour, seed), &lang);
        (lines.len() > 2).then_some(lines)
    });
    let lines = found.expect("some full armour has a mail piece among plate");
    assert!(
        lines.iter().all(|line| line.contains("%: Cut −")),
        "{lines:?}"
    );
}

#[test]
fn other_things_say_nothing() {
    let lang = Lang::new(Language::English);
    assert!(armour_lines(&made(ItemKind::Sword, 1), &lang).is_empty());
    assert!(armour_lines(&made(ItemKind::Shoes, 1), &lang).is_empty());
}
