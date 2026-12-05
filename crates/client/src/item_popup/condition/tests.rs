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
    condition_line(item, &Lang::new(Language::English)).map(|(words, _)| words)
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
