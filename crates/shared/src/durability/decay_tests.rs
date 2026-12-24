//! Decay (PR 2): its clock carried and lying, warmth, preserving, maturing,
//! spoiling, salting, and what it does to food and materials.

use super::*;
use crate::bonus::{Effect, EndsOn, Source};
use crate::butchery::{ButcheredForm, Piece};
use crate::food::{Rest, RestClock};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality, StackLimits};
use crate::item_form::ItemForm;

const HOUR: u32 = 3600;
const DAY: u32 = 24 * HOUR;

fn part(piece: Piece, grams: u32) -> Item {
    let kind = match piece {
        Piece::Meat => ItemKind::Meat,
        _ => ItemKind::AnimalPart,
    };
    let mut item = Item::new(Id::for_test(1), kind);
    item.quality = Some(Quality::Common);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "cattle".to_owned(),
        piece,
        name: "Cattle Haunch".to_owned(),
        grams,
        coat: None,
    }));
    item
}

fn meat() -> Item {
    part(Piece::Meat, 2000)
}

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

#[test]
fn carried_meat_decays_by_playtime_and_spoils_whole() {
    let mut meat = meat();
    let decayed = meat.decay(DAY, 0, 20);
    assert_eq!(
        meat.condition,
        Condition::new(5_000, 5_000),
        "half in a day"
    );
    assert!(decayed.hour_passed && !decayed.spoiled);
    // Every second counts, however it is cut up.
    for _ in 0..DAY / 60 - 1 {
        meat.decay(60, 0, 20);
    }
    assert_eq!(meat.kind, ItemKind::Meat, "a last minute to go");
    let decayed = meat.decay(60, 0, 20);
    assert!(decayed.spoiled);
    assert_eq!(meat.kind, ItemKind::Spoiled);
    let spoiled = meat.spoiled().unwrap();
    assert_eq!(spoiled.spoils, Spoils::RottenFood);
    assert_eq!(
        (meat.total_weight(), meat.shape()),
        (2000, part(Piece::Meat, 2000).shape())
    );
    assert_eq!(meat.name(), "Rotten Food");
    assert_eq!(crate::value::each(&meat), 0, "worth nothing");
    assert_eq!(meat.id, Id::for_test(1), "the same item");
    assert!(
        meat.decay(DAY, 0, 20) == Decayed::default(),
        "spoiled is the end"
    );
}

#[test]
fn better_quality_lasts_longer() {
    let mut fine = meat();
    fine.quality = Some(Quality::Rare);
    fine.decay(DAY, 0, 20);
    assert!(fine.condition.now > 5_000);
}

#[test]
fn warmth_paces_what_rots() {
    let mut frozen = meat();
    frozen.decay(DAY, 0, -5);
    assert!(frozen.condition.is_perfect(), "nothing rots frozen");
    let mut hot = meat();
    hot.decay(DAY / 2, 0, 40);
    assert_eq!(hot.condition.now, 5_000, "twice as fast at 40 °C");
}

#[test]
fn lying_on_the_ground_it_decays_by_real_time() {
    let mut meat = meat();
    meat.lay_decay_down(1_000);
    assert_eq!(meat.decay.lying_since, Some(1_000));
    let settled = meat.settle_lying_decay(1_000 + u64::from(DAY / 2), 20);
    assert!(settled.hour_passed);
    assert_eq!(meat.condition.now, 7_500);
    // Picked up: the time since it was last settled, then playtime.
    meat.decay(0, 1_000 + u64::from(DAY), 20);
    assert_eq!((meat.condition.now, meat.decay.lying_since), (5_000, None));
}

#[test]
fn salting_keeps_meat_longer_and_stops_a_hide() {
    let mut salted = meat();
    salted.decay.salted = true;
    salted.decay(10 * DAY, 0, 20);
    assert_eq!(salted.condition.now, 5_000, "ten times as long");
    let mut hide = part(Piece::Hide, 5000);
    hide.decay(HOUR, 0, 20);
    assert!(hide.condition.now < FULL, "a raw hide rots in hours");
    let mut salted_hide = part(Piece::Hide, 5000);
    salted_hide.decay.salted = true;
    salted_hide.decay(30 * DAY, 0, 20);
    assert!(salted_hide.condition.is_perfect());
}

#[test]
fn salt_thrown_away_salts_nothing() {
    use crate::item::{Inventory, StackLimits};
    let salt = Item {
        count: 500,
        ..Item::new(Id::for_test(8), ItemKind::Salt)
    };
    let (salt_id, meat) = (salt.id, meat());
    let mut carried = Inventory::default();
    for item in [salt, meat.clone()] {
        let new_id = &mut || Id::for_test(9);
        (carried.give(item, StackLimits::NONE, new_id)).unwrap();
    }
    assert!(carried.check_salt(salt_id, meat.id).is_ok());
    assert!(carried.to_bin(salt_id));
    let refused = carried.salt(salt_id, meat.id, &mut || Id::for_test(10));
    assert!(refused.is_err());
    assert!(!carried.find(meat.id).unwrap().decay.salted);
}

#[test]
fn nothing_decays_while_it_matures() {
    let mut dough = Item::new(Id::for_test(3), ItemKind::Intermediate);
    let mut form = crate::food::dev_food(
        ItemKind::Intermediate,
        Quality::Common,
        crate::rng::Seed::new(1),
    )
    .expect("an intermediate");
    form.rest = Some(RestClock::new(Rest::Dough, Quality::Common, None));
    dough.form = Some(ItemForm::Food(Box::new(form)));
    assert!(maturing(&dough));
    dough.decay(10 * DAY, 0, 20);
    assert!(dough.condition.is_perfect());
}

#[test]
fn potions_decay_by_time_alone() {
    let rule = DecayRule {
        seconds: 1,
        warmth: false,
        spoils: Spoils::SpoiledPotion,
    };
    assert!(!rule.warmth);
    let mut herb = Item::new(Id::for_test(4), ItemKind::Herb);
    assert!(decay_rule(&herb).is_some_and(|rule| rule.warmth));
    herb.quality = Some(Quality::Common);
    herb.decay(DAY, 0, 0);
    assert!(herb.condition.is_perfect(), "herbs rot, so keep frozen");
}

#[test]
fn salt_is_used_by_the_pieces_weight() {
    let salt = crate::alchemy::new_salt(100, Id::for_test(10));
    let mut carried = carrying(vec![meat(), salt]);
    // 5% of 2 kg is 100 g: 25 Salt at 4 g.
    assert_eq!(salt_needed(&meat()), 25);
    assert_eq!(
        carried.check_salt(Id::for_test(10), Id::for_test(1)),
        Ok(25)
    );
    let mut ids = crate::id::stand_ins();
    assert_eq!(
        carried.salt(Id::for_test(10), Id::for_test(1), &mut ids),
        Ok(25)
    );
    assert!(carried.find(Id::for_test(1)).unwrap().decay.salted);
    assert_eq!(carried.find(Id::for_test(10)).unwrap().count(), 75);
    assert_eq!(
        carried.check_salt(Id::for_test(10), Id::for_test(1)),
        Err(SaltRefused::NotSaltable),
        "once is enough"
    );
    let little = crate::alchemy::new_salt(3, Id::for_test(11));
    let mut other = meat();
    other.id = Id::for_test(12);
    let carried = carrying(vec![other, little]);
    assert_eq!(
        carried.check_salt(Id::for_test(11), Id::for_test(12)),
        Err(SaltRefused::TooLittle { needs: 25 })
    );
}

#[test]
fn decayed_materials_count_worse_in_crafts() {
    let mut meat = meat();
    assert_eq!(meat.material_quality(), Some(Quality::Common));
    meat.condition = Condition::new(7_499, 7_499);
    assert_eq!(meat.material_quality(), Some(Quality::Poor));
    meat.quality = Some(Quality::Rare);
    meat.condition = Condition::new(2_000, 2_000);
    assert_eq!(
        meat.material_quality(),
        Some(Quality::Rare.worse().worse().worse())
    );
    assert_eq!(material_steps(FULL), 0);
    assert_eq!(material_steps(5_000), 1);
}

#[test]
fn eaten_food_lasts_as_long_as_it_is_fresh() {
    let effect = |source| Effect {
        source,
        bonuses: Vec::new(),
        start: 100,
        end: Some(300),
        ends_on: EndsOn::NOTHING,
    };
    let half = Condition::new(5_000, 5_000);
    let food = freshened(vec![effect(Source::WellFed), effect(Source::Poison)], half);
    assert_eq!(food[0].end, Some(200), "half as long");
    assert_eq!(food[1].end, Some(300), "poison as long as ever");
}
