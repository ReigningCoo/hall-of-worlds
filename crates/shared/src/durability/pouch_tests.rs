//! Herbs kept in Herb Pouches, and what else is tied to the belt.

use super::*;
use crate::herb::{Herbs, new_item};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Placed, Quality, Rotation};

const DAY: u32 = 24 * 3600;

fn herb(n: u128) -> Item {
    let herbs = Herbs::built_in();
    let mut herb = new_item(herbs.get("roseroot").unwrap(), 5, Id::for_test(n), None);
    herb.quality = Some(Quality::Common);
    herb
}

fn holding(kind: ItemKind, quality: Quality, item: Item) -> Item {
    let mut holder = Item::new(Id::for_test(1), kind);
    holder.quality = Some(quality);
    holder.contents.push(Placed {
        item,
        x: 0,
        y: 0,
        rotation: Rotation::None,
    });
    holder
}

/// Hundredths of a percent gone from the herbs in it.
fn gone(holder: &Item) -> u16 {
    FULL - holder.contents[0].item.condition.now
}

#[test]
fn a_herb_pouch_doubles_with_each_quality_and_once_more_kept_cool() {
    use Quality::*;
    let qualities = [Poor, Common, Uncommon, Rare, Epic, Legendary];
    let times = qualities.map(|quality| herb_pouch_times(Some(quality), false));
    assert_eq!(times, [2, 4, 8, 16, 32, 64]);
    for quality in qualities {
        let warm = herb_pouch_times(Some(quality), false);
        assert_eq!(herb_pouch_times(Some(quality), true), warm * 2);
    }
}

#[test]
fn herbs_in_a_pouch_rot_that_much_slower_however_the_time_is_cut_up() {
    let mut loose = herb(2);
    loose.decay(7 * DAY, 0, 20);
    let loose = FULL - loose.condition.now;
    assert_eq!(loose, 5_000, "half of a herb's 14 days");
    for (quality, times) in [
        (Quality::Poor, 2),
        (Quality::Common, 4),
        (Quality::Epic, 32),
    ] {
        let mut whole = holding(ItemKind::HerbPouch, quality, herb(2));
        let mut cut = whole.clone();
        whole.decay(7 * DAY, 0, 20);
        assert_eq!(gone(&whole), loose / times, "{quality:?}");
        for _ in 0..7 * 24 * 60 {
            cut.decay(60, 0, 20);
        }
        assert!(gone(&whole).abs_diff(gone(&cut)) <= 1, "{quality:?}");
    }
}

#[test]
fn a_pouch_lying_on_the_ground_keeps_its_herbs_too() {
    let mut pouch = holding(ItemKind::HerbPouch, Quality::Common, herb(2));
    pouch.lay_decay_down(1_000);
    pouch.settle_lying_decay(1_000 + u64::from(7 * DAY), 20);
    assert_eq!(gone(&pouch), 1_250);
}

#[test]
fn only_herbs_in_a_herb_pouch_are_kept() {
    let mut bag = holding(ItemKind::Bag, Quality::Epic, herb(2));
    bag.decay(7 * DAY, 0, 20);
    assert_eq!(gone(&bag), 5_000);
}

#[test]
fn what_is_tied_to_the_belt_decays_as_in_the_pack() {
    let mut carried = Inventory::default();
    let pouch = holding(ItemKind::HerbPouch, Quality::Common, herb(2));
    carried.bag_slots.push(pouch);
    let keyring = {
        let mut keyring = holding(ItemKind::Keyring, Quality::Epic, herb(3));
        keyring.id = Id::for_test(4);
        keyring
    };
    carried.bag_slots.push(keyring);
    assert_eq!(carried.kept_times_of(Id::for_test(2)), 4);
    assert_eq!(carried.kept_times_of(Id::for_test(1)), 1);
    carried.decay(7 * DAY, 0);
    let warm = crate::food::warmth_percent(crate::food::CARRIED_CELSIUS);
    let gone_of = |at: usize| u32::from(gone(&carried.bag_slots[at]));
    assert_eq!(gone_of(1), (5_000 * warm / 100).min(u32::from(FULL)));
    assert_eq!(gone_of(0), 1_250 * warm / 100);
}
