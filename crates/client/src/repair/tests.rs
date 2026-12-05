use shared::durability::{Condition, FULL, RepairAt, Repairable};
use shared::id::Id;
use shared::item::{Item, ItemKind};

use super::colours::row_colour;
use super::panel::Tab;
use super::rows::{condition_words, on_tab, percent};

#[test]
fn percentages_read_to_a_tenth() {
    assert_eq!(percent(8_745), "87.4%");
    assert_eq!(percent(5_000), "50%");
    assert_eq!(
        condition_words(Condition::new(4_000, 9_000)),
        "40% (repairs to 90%)"
    );
    assert_eq!(condition_words(Condition::new(0, FULL)), "Broken");
}

#[test]
fn each_tab_lists_its_own() {
    let item = Item::new(Id::for_test(1), ItemKind::Sword);
    let found = |at, worn| Repairable {
        item: &item,
        at,
        worn,
    };
    assert!(on_tab(Tab::Wearing, &found(RepairAt::Carried, true)));
    assert!(!on_tab(Tab::Carrying, &found(RepairAt::Carried, true)));
    assert!(on_tab(Tab::Carrying, &found(RepairAt::Carried, false)));
    assert!(on_tab(Tab::Nearby, &found(RepairAt::Bench, false)));
    assert!(on_tab(Tab::Nearby, &found(RepairAt::Lying, false)));
    assert!(on_tab(Tab::Everything, &found(RepairAt::Lying, false)));
    assert!(!on_tab(Tab::Wearing, &found(RepairAt::Lying, false)));
}

#[test]
fn rows_go_by_effectiveness_not_condition() {
    // Half its condition works at 75%: nearer green than half-way.
    let half = Condition::new(5_000, FULL);
    assert_eq!(row_colour(half.effectiveness()), row_colour(7_500));
    assert_ne!(row_colour(half.effectiveness()), row_colour(5_000));
}
