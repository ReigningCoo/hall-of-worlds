use super::*;
use crate::id::Id;
use crate::item::{Item, ItemKind, Quality, StackLimits};

#[test]
fn effectiveness_is_weighted_to_the_top_end() {
    // The owner's table: 100, 94, 75, 44, 19, 0.
    let at = |percent: u16| effectiveness(percent * 100) / 100;
    assert_eq!(
        [100, 75, 50, 25, 10, 0].map(at),
        [100, 93, 75, 43, 19, 0],
        "in whole hundredths, rounded down: 93.75% and 43.75%"
    );
    assert_eq!(effectiveness(7_500), 9_375);
    assert_eq!(effectiveness(FULL), FULL);
    assert_eq!(effectiveness(u16::MAX), FULL, "past full counts as full");
}

#[test]
fn a_condition_never_passes_its_ceiling_or_full() {
    assert_eq!(Condition::new(9_000, 8_000), Condition::new(8_000, 8_000));
    assert_eq!(Condition::new(20_000, 20_000), Condition::PERFECT);
    assert!(Condition::default().is_perfect());
    assert!(Condition::new(0, 5_000).is_broken());
}

#[test]
fn counted_stacks_join_at_the_count_weighted_average() {
    let one = Condition::new(9_000, 10_000);
    let other = Condition::new(5_001, 6_000);
    // (9000 × 3 + 5001) / 4 = 8000.25, rounded down; (10000 × 3 + 6000) / 4.
    assert_eq!(one.joined(3, other, 1), Condition::new(8_000, 9_000));
}

#[test]
fn counted_items_in_different_condition_still_stack_and_average() {
    let mut stack = Item::new(Id::for_test(1), ItemKind::CopperCoin);
    stack.count = 3;
    stack.condition = Condition::new(9_000, 9_000);
    let mut part = Item::new(Id::for_test(2), ItemKind::CopperCoin);
    part.condition = Condition::new(5_000, 9_000);
    assert!(part.looks_like(&stack));
    assert_eq!(StackLimits::default().room(&stack, &part), 1);
    stack.put_on(part);
    assert_eq!(stack.count, 4);
    assert_eq!(stack.condition, Condition::new(8_000, 9_000));
}

#[test]
fn single_items_in_different_condition_keep_apart() {
    let whole = Item::new(Id::for_test(1), ItemKind::Keepsake);
    let mut worn = Item::new(Id::for_test(2), ItemKind::Keepsake);
    worn.condition = Condition::new(5_000, FULL);
    assert!(!worn.looks_like(&whole));
}

#[test]
fn items_saved_before_durability_load_perfect() {
    let mut item = Item::new(Id::for_test(1), ItemKind::Keepsake);
    item.condition = Condition::new(1, 2);
    let saved = ron::to_string(&item).unwrap();
    let back: Item = ron::from_str(&saved).unwrap();
    assert_eq!(back.condition, Condition::new(1, 2), "kept when saved");
    let fields = ",condition:(now:1,ceiling:2),decay:(part:0,lying_since:None,salted:false)";
    let old = saved.replace(fields, "");
    assert_ne!(old, saved, "the fields were written as expected");
    let old: Item = ron::from_str(&old).unwrap();
    assert!(old.condition.is_perfect());
    assert_eq!(old.decay, Decay::default(), "nor a decay clock");
}

#[test]
fn value_goes_with_condition() {
    let mut item = Item::new(Id::for_test(1), ItemKind::Keepsake);
    let whole = crate::value::each(&item);
    item.condition = Condition::new(5_000, FULL);
    assert_eq!(crate::value::each(&item), whole / 2);
}

#[test]
fn every_carried_tool_wears_whatever_its_craft() {
    use ItemKind::*;
    for kind in [
        Saw,
        Chisel,
        Anvil,
        SmallAnvil,
        Tongs,
        RoundKnife,
        Awl,
        Last,
        Stamps,
        Cards,
        Spindle,
        BandLoom,
        Vat,
        Shears,
        Needle,
        JewellersHammer,
        Pliers,
        Blowpipe,
        Graver,
        Burnisher,
        GlassPot,
        BlowingIron,
        Jacks,
        Pontil,
        WedgingWire,
        TurningTool,
        GlazeMop,
        Whetstone,
        Pan,
        Retort,
        Lantern,
        Windlass,
    ] {
        assert_eq!(wears(kind), Some(Wears::Tool), "{kind:?}");
    }
}

#[test]
fn kinds_wear_by_their_family() {
    use ItemKind::*;
    assert_eq!(wears(Sword), Some(Wears::Weapon));
    assert_eq!(wears(Bow), Some(Wears::Weapon));
    assert_eq!(wears(Arrow), None, "ammunition keeps its damaged flag");
    assert_eq!(wears(Helmet), Some(Wears::Armour));
    assert_eq!(wears(Shield), Some(Wears::Shield));
    assert_eq!(wears(Boots), Some(Wears::Footwear));
    assert_eq!(wears(Tunic), Some(Wears::Clothes));
    assert_eq!(wears(Backpack), Some(Wears::Bag));
    assert_eq!(wears(Scabbard), Some(Wears::Bag));
    for kind in [Ring, Fruit, Ingot, Table, Cask, Key, GoldCoin] {
        assert_eq!(wears(kind), None, "{kind:?}");
    }
}

#[test]
fn quality_toughens_and_lengthens_decay() {
    let mut meat = Item::new(Id::for_test(1), ItemKind::RawMeat);
    let common = rules(&meat).decay.unwrap().seconds;
    meat.quality = Some(Quality::Rare);
    assert_eq!(rules(&meat).decay.unwrap().seconds, common * 130 / 100);
    assert_eq!(rules(&meat).decay.unwrap().spoils, Spoils::RottenFood);
    assert!(rules(&meat).wear.is_none());
    let mut sword = Item::new(Id::for_test(2), ItemKind::Sword);
    sword.quality = Some(Quality::Poor);
    let wear = rules(&sword).wear.unwrap();
    assert_eq!(
        (wear.toughness, wear.hardness),
        (85, 100),
        "steel when unformed"
    );
    assert!(rules(&sword).decay.is_none());
}
