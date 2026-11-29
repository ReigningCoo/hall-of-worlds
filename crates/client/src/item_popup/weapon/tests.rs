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
fn a_weapon_says_its_damage_and_split() {
    let lang = Lang::new(Language::English);
    let lines = weapon_lines(&made(ItemKind::Dagger), 100, &lang);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("Damage "), "{}", lines[0]);
    assert!(lines[0].contains('–'), "{}", lines[0]);
    assert!(lines[1].contains("Stab"), "{}", lines[1]);
    assert!(!lines[1].contains("Blunt"), "{}", lines[1]);
}

#[test]
fn stronger_hands_do_more() {
    let lang = Lang::new(Language::English);
    let sword = made(ItemKind::Sword);
    let weak = weapon_lines(&sword, 50, &lang);
    let strong = weapon_lines(&sword, 400, &lang);
    assert_ne!(weak[0], strong[0]);
}

#[test]
fn other_things_say_nothing() {
    let lang = Lang::new(Language::English);
    assert!(weapon_lines(&made(ItemKind::Bag), 100, &lang).is_empty());
}

#[test]
fn tenths_round_to_one_place() {
    assert_eq!(tenths(1234), "1.2");
    assert_eq!(tenths(1250), "1.3");
    assert_eq!(tenths(500), "0.5");
}
