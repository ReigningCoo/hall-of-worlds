use super::*;
use crate::creature::{CreatureKind, Location, Size};
use crate::id::{Id, stand_ins};
use crate::item::{Holder, Inventory, Item, ItemKind, Made, StackLimits};
use crate::wear::WearRefused;

fn id(n: u128) -> Id {
    Id::for_test(n)
}

/// `kind` made for `creature`'s size.
fn made_for(n: u128, kind: ItemKind, creature: CreatureKind) -> Item {
    let def = creature.def();
    Item {
        made: Made::for_body(kind, def.size, def.fingers(), false),
        ..Item::new(id(n), kind)
    }
}

/// A creature with no grid of its own (a pet's) carrying `items`.
fn pet(creature: CreatureKind) -> Inventory {
    Inventory {
        creature,
        size: (0, 0),
        ..Inventory::default()
    }
}

#[test]
fn every_kind_is_tack_and_back() {
    for tack in Tack::ALL {
        assert_eq!(Tack::of(tack.kind()), Some(tack));
        assert_eq!(Item::new(id(1), tack.kind()).tack(), Some(tack));
    }
    assert_eq!(Tack::of(ItemKind::Pouch), None);
}

#[test]
fn beasts_wear_tack_and_people_dont() {
    assert!(may_wear(CreatureKind::Horse, Tack::Saddle));
    assert!(may_wear(CreatureKind::Horse, Tack::Collar));
    assert!(may_wear(CreatureKind::Wolf, Tack::Belt));
    assert!(!may_wear(CreatureKind::Wolf, Tack::Saddle));
    assert!(!may_wear(CreatureKind::Human, Tack::Collar));
    assert!(!may_wear(CreatureKind::Centaur, Tack::Saddle));
}

#[test]
fn larger_tack_holds_more() {
    for tack in Tack::ALL {
        let rows: Vec<_> = PACK_LIMITS.iter().filter(|row| row.0 == tack).collect();
        assert!(!rows.is_empty());
        for pair in rows.windows(2) {
            assert!(pair[0].1 < pair[1].1);
            assert!(pair[0].3 < pair[1].3);
        }
    }
    let collar = pack_grid(Tack::Collar, Size::Medium);
    let saddle = pack_grid(Tack::Saddle, Size::Large);
    assert!(collar.width * collar.height < saddle.width * saddle.height);
    // A size between rows takes the nearest below, a smaller one the smallest.
    assert_eq!(
        pack_grid(Tack::Saddle, Size::Giant),
        pack_grid(Tack::Saddle, Size::Huge)
    );
    assert_eq!(
        pack_grid(Tack::Saddle, Size::Small),
        pack_grid(Tack::Saddle, Size::Medium)
    );
}

#[test]
fn a_pet_carries_only_in_its_tack() {
    let horse = CreatureKind::Horse;
    let mut inventory = pet(horse);
    let apple = Item::new(id(9), ItemKind::Rivets);
    let apple = inventory
        .give(apple, StackLimits::NONE, &mut stand_ins())
        .expect_err("no grid of its own");
    assert!(inventory.worn_pack().is_none());

    inventory
        .wear_new(made_for(1, ItemKind::Saddle, horse))
        .expect("a horse wears a saddle");
    assert_eq!(inventory.worn_pack(), Some(id(1)));
    inventory
        .give(apple, StackLimits::NONE, &mut stand_ins())
        .expect("room in the saddlebags");
    let bags = inventory.grid(Holder::Inside(id(1))).expect("its grid");
    assert_eq!(bags.len(), 1);
}

#[test]
fn one_piece_of_tack_at_a_time() {
    let horse = CreatureKind::Horse;
    let mut inventory = pet(horse);
    inventory
        .wear_new(made_for(1, ItemKind::PetCollar, horse))
        .expect("a collar");
    assert!(
        inventory
            .wear_new(made_for(2, ItemKind::Saddle, horse))
            .is_err()
    );
}

#[test]
fn people_and_the_wrong_animals_are_refused() {
    let mut person = pet(CreatureKind::Human);
    assert_eq!(
        person.wear_new(made_for(1, ItemKind::PetCollar, CreatureKind::Human)),
        Err(WearRefused::WrongBody(Location::Neck))
    );
    let wolf = CreatureKind::Wolf;
    let mut wolf_kit = pet(wolf);
    assert_eq!(
        wolf_kit.wear_new(made_for(1, ItemKind::Saddle, wolf)),
        Err(WearRefused::WrongBody(Location::Torso))
    );
    assert!(
        wolf_kit
            .wear_new(made_for(2, ItemKind::PackBelt, wolf))
            .is_ok()
    );
}

/// A donkey wearing a Pack Belt with three rivets in it, as one was saved before the
/// belt became Panniers.
const OLD_BELT: &str = r#"
(creature:Donkey,outfitted:false,items:[],size:(0,0),own_cells:None,
worn:[(id:("00000000-0000-6000-8000-000000000001"),kind:PackBelt,
contents:[(item:(id:("00000000-0000-6000-8000-000000000002"),kind:Rivets,contents:[],
made:(size:Medium,smallest:Medium,largest:Medium,fingers:None,magical:false),quality:None,
made_at:None,name:None,set:None,form:None,favour:None,known:(magic:false,favour:false),
above:[],count:3,quest:None,coating:None,quenched:None,pattern:None,condition:(now:10000,
ceiling:10000),decay:(part:0,lying_since:None,salted:false),locked:false),x:0,y:0,
rotation:r#None)],made:(size:Medium,smallest:Small,largest:Large,fingers:None,
magical:false),quality:None,made_at:None,name:None,set:None,form:Some(Tack((tack:Belt,
leather:Leather))),favour:None,known:(magic:false,favour:false),above:[],count:1,quest:None,
coating:None,quenched:None,pattern:None,condition:(now:10000,ceiling:10000),decay:(part:0,
lying_since:None,salted:false),locked:false)],bin:None,bag_slots:[])
"#;

#[test]
fn a_saved_pack_belt_loads_as_panniers_with_its_contents() {
    let donkey: Inventory = ron::from_str(OLD_BELT).expect("an old save loads");
    let panniers = &donkey.worn[0];
    assert_eq!(panniers.kind, ItemKind::PackBelt);
    assert_eq!(panniers.kind.def().name, "Panniers");
    assert_eq!(panniers.tack(), Some(Tack::Belt));
    let [inside] = &panniers.contents[..] else {
        panic!("{:?}", panniers.contents);
    };
    assert_eq!((inside.item.kind, inside.item.count), (ItemKind::Rivets, 3));
}
