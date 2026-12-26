use super::*;
use crate::combat::{DamageType, Met};
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, Quality};
use crate::rng::Seed;
use crate::shield::{Construction, Rim};

fn rule(hardness: u16) -> WearRule {
    WearRule {
        wears: Wears::Weapon,
        hardness,
        toughness: 100,
    }
}

#[test]
fn the_softer_side_wears_and_two_hard_things_both_wear_less() {
    let base = 1000;
    // The owner's table, ignoring quality.
    assert_eq!(met_wear(base, 100, rule(100)), 1000, "steel on steel");
    assert_eq!(
        met_wear(base, 200, rule(200)),
        500,
        "adamantine on adamantine"
    );
    assert_eq!(
        met_wear(base, 100, rule(200)),
        250,
        "an adamantine sword on steel"
    );
    assert_eq!(
        met_wear(base, 200, rule(100)),
        2000,
        "steel armour by adamantine"
    );
}

#[test]
fn quality_makes_it_tougher() {
    let rare = WearRule {
        toughness: toughness(Some(Quality::Rare)),
        ..rule(100)
    };
    assert!(met_wear(1000, 100, rare) < met_wear(1000, 100, rule(100)));
}

#[test]
fn a_blade_on_flesh_barely_wears() {
    let on_flesh = blow_wear(rule(100), SOFT);
    let on_plate = blow_wear(rule(100), 100);
    // In thousandths of a hundredth.
    assert_eq!(on_plate, BLOW_WEAR * 1000);
    assert_eq!(on_flesh * 10, on_plate);
    assert_eq!(blow_wear(rule(200), SOFT), 0, "adamantine never notices");
}

#[test]
fn fine_steel_wears_slowly_on_flesh() {
    let id = Id::for_test(1);
    let worn_by_blows = |quality| {
        // With no form, of its kind's usual steel.
        let mut sword = Item::new(id, ItemKind::Sword);
        sword.quality = Some(quality);
        let mut inventory = Inventory::default();
        inventory.worn.push(sword);
        let mut owed = WearOwed::default();
        (0..1_000)
            .filter(|_| inventory.wear_striker(&mut owed, id, &Met::FLESH))
            .count()
    };
    assert_eq!(worn_by_blows(Quality::Common), 1_000, "every blow");
    assert_eq!(worn_by_blows(Quality::Uncommon), 869);
    let artifact = worn_by_blows(Quality::Artifact);
    assert!((500..869).contains(&artifact), "{artifact}");
}

#[test]
fn armour_wears_by_what_it_takes_off_and_by_biting_heads() {
    let armour = rule(100);
    let plain = armour_wear(armour, 1000, 100, 1000);
    assert_eq!(plain, ARMOUR_WEAR_PER_HEALTH as u16);
    assert!(armour_wear(armour, 1000, 100, 1500) > plain, "flanges bite");
    assert!(armour_wear(armour, 200, 100, 1000) < plain);
}

#[test]
fn cuts_split_planks_blows_dent_metal_and_rims_slow_it() {
    let planks = construction_wear(Construction::Planks, DamageType::Cut);
    let metal = construction_wear(Construction::Metal, DamageType::Cut);
    assert!(planks > metal);
    let dented = construction_wear(Construction::Metal, DamageType::Blunt);
    assert!(dented > metal);
    let rattan = construction_wear(Construction::Rattan, DamageType::Cut);
    assert!(rattan < planks, "rattan doesn't split");
    assert!(rim_wear(Rim::Iron) < rim_wear(Rim::None));
}

#[test]
fn wearing_down_never_lowers_the_ceiling_and_stops_at_broken() {
    let mut item = Item::new(Id::for_test(1), ItemKind::Keepsake);
    assert!(item.wear_down(2_500));
    assert_eq!(item.condition, Condition::new(7_500, FULL));
    assert!(item.wear_down(u16::MAX));
    assert!(item.condition.is_broken());
    assert_eq!(item.condition.ceiling, FULL);
    assert!(!item.wear_down(1), "already broken");
}

#[test]
fn loot_falls_a_little_worn_and_food_not_at_all() {
    let mut rng = Seed::new(4).rng();
    for n in 0..50 {
        let mut sword = Item::new(Id::for_test(n), ItemKind::Sword);
        sword.as_loot(&mut rng);
        assert!((LOOT_LEAST..=FULL).contains(&sword.condition.now));
        assert_eq!(sword.condition.ceiling, FULL);
    }
    let mut apple = Item::new(Id::for_test(99), ItemKind::Fruit);
    apple.as_loot(&mut rng);
    assert!(apple.condition.is_perfect());
}

#[test]
fn struck_armour_and_a_parrying_weapon_wear() {
    let (armour, sword) = (Id::for_test(1), Id::for_test(2));
    let mut inventory = Inventory::default();
    inventory
        .worn
        .push(Item::new(armour, ItemKind::TorsoArmour));
    inventory.worn.push(Item::new(sword, ItemKind::Sword));
    let mut owed = WearOwed::default();
    let met = Met::FLESH.with_layer(armour, 1000).meeting(100);
    let by = Striking {
        hardness: 100,
        bite: 1000,
        damage: DamageType::Cut,
    };
    assert!(inventory.wear_struck(&mut owed, &met, by, Some(sword)));
    let now = |id| inventory.find(id).map(|item| item.condition.now);
    assert!(now(armour) < Some(FULL));
    assert!(
        now(sword) < Some(FULL),
        "with no shield, the weapon parried"
    );
    let flesh = Met::FLESH;
    assert!(
        !inventory.wear_struck(&mut owed, &flesh, by, None),
        "nothing met"
    );
}
