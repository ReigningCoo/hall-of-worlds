use shared::id::Id;
use shared::item::ItemKind;
use shared::lang::{Lang, Language};

use super::*;

fn sword(now: u16, ceiling: u16) -> Item {
    let mut item = Item::new(Id::for_test(1), ItemKind::Sword);
    item.condition = Condition::new(now, ceiling);
    item
}

fn line(item: &Item) -> Option<String> {
    line_kept(item, 1)
}

fn line_kept(item: &Item, kept: u64) -> Option<String> {
    condition_line(item, kept, &Lang::new(Language::English)).map(|(words, _)| words)
}

#[test]
fn a_perfect_item_says_nothing() {
    assert_eq!(line(&sword(FULL, FULL)), None);
}

#[test]
fn a_worn_item_says_its_condition_and_any_lower_ceiling() {
    assert_eq!(
        line(&sword(8_745, FULL)).as_deref(),
        Some("Condition 87.4%")
    );
    assert_eq!(
        line(&sword(5_000, 9_500)).as_deref(),
        Some("Condition 50% (repairs to 95%)")
    );
    assert_eq!(line(&sword(0, FULL)).as_deref(), Some("Broken"));
    assert_eq!(
        line(&sword(0, 9_000)).as_deref(),
        Some("Broken (repairs to 90%)")
    );
}

#[test]
fn percentages_go_to_a_tenth() {
    assert_eq!(percent(10_000), "100");
    assert_eq!(percent(8_749), "87.4");
    assert_eq!(percent(5), "0");
}

fn meat(now: u16, salted: bool) -> Item {
    let mut item = Item::new(Id::for_test(2), ItemKind::Meat);
    item.quality = Some(shared::item::Quality::Common);
    item.condition = Condition::new(now, now);
    item.decay.salted = salted;
    item
}

#[test]
fn what_decays_says_how_fresh_it_is_and_how_long_it_has() {
    // Meat lasts 2 days carried at Common: 48 hours fresh, 24 at half.
    assert_eq!(
        line(&meat(FULL, false)).as_deref(),
        Some("Fresh 100%, spoils in about 48 hours")
    );
    assert_eq!(
        line_kept(&meat(FULL, false), 4).as_deref(),
        Some("Fresh 100%, spoils in about 192 hours"),
        "kept four times longer"
    );
    assert_eq!(
        line(&meat(5_000, false)).as_deref(),
        Some("Fresh 50%, spoils in about 24 hours")
    );
    assert_eq!(
        line(&meat(10, false)).as_deref(),
        Some("Fresh 0.1%, spoils within the hour")
    );
    assert_eq!(
        line(&meat(5_000, true)).as_deref(),
        Some("Fresh 50%, salted: spoils in about 240 hours")
    );
}
