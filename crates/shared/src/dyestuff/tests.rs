use super::*;
use crate::fruit::Fruits;
use crate::herb::Herbs;
use crate::id::Id;
use crate::item::{ItemKind, StackLimits};
use crate::rng::Seed;
use crate::value;
use crate::vegetable::Vegetables;

#[test]
fn every_dyestuff_is_in_order_with_a_unique_key() {
    for (at, dyestuff) in Dyestuff::ALL.into_iter().enumerate() {
        assert_eq!(dyestuff as usize, at, "{dyestuff:?}");
        assert_eq!(Dyestuff::of_key(dyestuff.key()), Some(dyestuff));
    }
}

#[test]
fn every_dye_plant_is_in_its_table() {
    for dye in PLANT_DYES {
        let known = match dye.plant {
            Plant::Herb => Herbs::built_in().get(dye.key).is_some(),
            Plant::Fruit => Fruits::built_in().get(dye.key).is_some(),
            Plant::Vegetable => Vegetables::built_in().get(dye.key).is_some(),
        };
        assert!(known, "{}", dye.key);
    }
}

#[test]
fn the_research_mordants() {
    assert_eq!(Dyestuff::Indigo.dyeing().mordant, Mordant::None);
    assert_eq!(Dyestuff::Kermes.dyeing().mordant, Mordant::Alum);
    assert_eq!(Dyestuff::OakGalls.dyeing().mordant, Mordant::Iron);
    let woad = Dyeing::of_plant(Plant::Herb, "woad").unwrap();
    assert_eq!(woad.mordant, Mordant::None);
    assert_eq!(
        Dyeing::of_plant(Plant::Herb, "madder").unwrap().mordant,
        Mordant::Alum
    );
    assert_eq!(Dyeing::of_plant(Plant::Herb, "garlic"), None);
    assert_eq!(Dyestuff::every_dyeing().count(), 16);
}

#[test]
fn dyestuffs_stack_by_dyestuff_without_quality() {
    let kermes = new_item(Dyestuff::Kermes, 1, Id::stand_in(1), None);
    let more = new_item(Dyestuff::Kermes, 2, Id::stand_in(2), None);
    let indigo = new_item(Dyestuff::Indigo, 1, Id::stand_in(3), None);
    assert_eq!(kermes.kind, ItemKind::Dyestuff);
    assert!(kermes.quality.is_none() && kermes.is_counted());
    assert_eq!(kermes.name(), "Kermes");
    assert_eq!(kermes.own_weight(), 50);
    assert!(kermes.looks_like(&more) && !kermes.looks_like(&indigo));
    assert!(StackLimits::default().room(&kermes, &more) > 0);
    assert_eq!(Dyeing::of(&kermes), Some(Dyestuff::Kermes.dyeing()));
}

#[test]
fn murex_is_the_dearest_by_weight() {
    let murex = value::each(&new_item(Dyestuff::MurexPurple, 1, Id::stand_in(1), None));
    let galls = value::each(&new_item(Dyestuff::OakGalls, 1, Id::stand_in(2), None));
    assert!(murex > galls, "{murex} {galls}");
    assert!(
        Dyestuff::ALL
            .iter()
            .all(|d| d.per_kg() <= Dyestuff::MurexPurple.per_kg())
    );
}

#[test]
fn give_item_rolls_alike_on_both_sides() {
    assert_eq!(dev_dyestuff(Seed::new(3)), dev_dyestuff(Seed::new(3)));
    let rolled: std::collections::HashSet<_> =
        (0..200).map(|n| dev_dyestuff(Seed::new(n))).collect();
    assert_eq!(rolled.len(), Dyestuff::ALL.len());
}
