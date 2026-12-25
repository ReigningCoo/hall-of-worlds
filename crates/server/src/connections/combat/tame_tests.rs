//! Tame through a connected client (companions plan PR 8): food offered to
//! an animal beside the player making it their pet where it stands, and
//! refused without food or for a people.

use shared::ability::Ability;
use shared::companion::tame::{TAMING, Taming, Untameable};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::item::{ItemKind, Quality};
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::skill::{SkillId, practice_for};

use super::tests::beside;
use crate::connections::tests::TestClient;

fn tame(target: Id) -> ClientMessage {
    ClientMessage::UseAbility {
        ability: Ability::Tame,
        target: Some(target),
    }
}

/// Gives the player `count` of this kind of item.
fn give(test: &mut TestClient, kind: ItemKind, count: u32) {
    test.send(&[ClientMessage::DevGiveItem(shared::protocol::DevGive {
        kind,
        size: None,
        magical: false,
        quality: Quality::Common,
        set: false,
        favour: None,
        seed: Some(1),
        count,
        identical: true,
        request: shared::item_form::RollRequest::NONE,
        herb: None,
        to: None,
    })]);
}

/// What came of each taming told since last asked.
fn tamings(messages: &[ServerMessage]) -> Vec<Taming> {
    let landed = messages.iter().filter_map(|message| match message {
        ServerMessage::AbilityLanded {
            landed: Landed::Tamed(taming),
            ..
        } => Some(*taming),
        _ => None,
    });
    landed.collect()
}

fn owns(test: &TestClient, id: Id) -> bool {
    test.client.companions.ids().any(|one| one == id)
}

#[test]
fn a_deer_offered_fruit_becomes_a_pet_where_it_stands() {
    let (mut test, id) = beside(CreatureKind::Deer);
    give(&mut test, ItemKind::Fruit, 20);
    let taming = SkillId::find(TAMING).unwrap();
    test.client.sheet.skills.practise(taming, practice_for(100));
    let mut outcomes = Vec::new();
    for _ in 0..8 {
        test.send(&[tame(id)]);
        assert!(test.client.fight.pending.is_some(), "food offered");
        test.land_for(80);
        outcomes.extend(tamings(&test.send(&[])));
        if owns(&test, id) {
            break;
        }
    }
    assert!(outcomes.contains(&Taming::Tamed), "{outcomes:?}");
    assert!(owns(&test, id), "the same creature is their pet");
    let population = test.world.populations.0.values().next().unwrap();
    let mob = population.mobs.iter().find(|mob| mob.id == id).unwrap();
    assert!(
        mob.companion().is_some(),
        "still on the level, now a companion"
    );
    assert!(test.client.sheet.skills.practice(taming) > practice_for(100));
}

/// The last look of `id` told among `messages`.
fn last_look(messages: &[ServerMessage], id: Id) -> Option<shared::mob::EntityLook> {
    let mut seen = messages.iter().filter_map(|message| match message {
        ServerMessage::EntitySeen(look) if look.id == id => Some(look.clone()),
        _ => None,
    });
    seen.next_back()
}

#[test]
fn a_tamed_pet_is_told_with_its_owner_and_told_again_when_renamed() {
    let (mut test, id) = beside(CreatureKind::Deer);
    test.client.name = "Ana".into();
    give(&mut test, ItemKind::Fruit, 20);
    let taming = SkillId::find(TAMING).unwrap();
    test.client.sheet.skills.practise(taming, practice_for(100));
    let mut told = Vec::new();
    for _ in 0..8 {
        test.send(&[tame(id)]);
        test.land_for(80);
        told.extend(test.send(&[]));
        if owns(&test, id) {
            break;
        }
    }
    let look = last_look(&told, id).expect("told afresh as it turns friendly");
    let owner = look.companion.expect("a companion").owner_name;
    assert_eq!(owner, "Ana", "named for its owner at once");
    let rename = shared::companion::CompanionAsk::Rename {
        who: id,
        name: "Bissy".into(),
    };
    let mut told = test.send(&[ClientMessage::Companion(rename)]);
    // Companions are told their new name by the server's tick.
    crate::companions::keep(std::slice::from_mut(&mut test.client), &mut test.world);
    told.extend(test.send(&[]));
    let look = last_look(&told, id).expect("told again under its new name");
    assert_eq!(look.name.as_deref(), Some("Bissy"));
}

#[test]
fn nothing_is_offered_without_food_it_eats() {
    let (mut test, id) = beside(CreatureKind::Deer);
    let told = test.send(&[tame(id)]);
    assert!(test.client.fight.pending.is_none());
    assert_eq!(tamings(&told), [Taming::NoFood]);
}

#[test]
fn peoples_are_never_tamed() {
    let (mut test, id) = beside(CreatureKind::Kobold);
    give(&mut test, ItemKind::Fruit, 1);
    let told = test.send(&[tame(id)]);
    assert!(test.client.fight.pending.is_none());
    let never = Taming::Untameable(Untameable::NotAnAnimal);
    assert_eq!(tamings(&told), [never]);
}

#[test]
fn an_animal_someone_else_tamed_first_is_theirs() {
    use crate::entities::companion::Tie;
    use shared::companion::{CompanionKind, Stance};
    let (mut test, id) = beside(CreatureKind::Deer);
    give(&mut test, ItemKind::Fruit, 20);
    test.send(&[tame(id)]);
    assert!(test.client.fight.pending.is_some(), "food offered");
    // Another player's offer lands before this one's.
    let place = test.client.visit.as_ref().unwrap().population();
    let other = Id::for_test(77);
    let tie = |owner| Tie::new(owner, CompanionKind::Pet, "Bissy".into(), Stance::Follow);
    assert!(test.world.tame_in_place(place, id, tie(other)));
    let food = test.client.inventory.count_of(ItemKind::Fruit);
    test.land_for(80);
    let told = tamings(&test.send(&[]));
    assert_eq!(told, [Taming::Untameable(Untameable::Owned)]);
    assert_eq!(test.client.inventory.count_of(ItemKind::Fruit), food);
    assert!(!owns(&test, id));
    assert!(
        !test
            .world
            .tame_in_place(place, id, tie(test.client.entity_id())),
        "a companion is never tamed again"
    );
}

#[test]
fn tamed_it_drops_what_it_had_and_can_wear_tack() {
    use crate::entities::companion::Tie;
    use shared::companion::{CompanionKind, Stance};
    use shared::item::Item;
    let (mut test, id) = beside(CreatureKind::Deer);
    let place = test.client.visit.as_ref().unwrap().population();
    let stuck = Item::new(Id::for_test(90), ItemKind::Dagger);
    assert!(crate::entities::lodge(&mut test.world, place, id, stuck).is_none());
    let owner = test.client.entity_id();
    let tie = Tie::new(owner, CompanionKind::Pet, "Bissy".into(), Stance::Follow);
    assert!(test.world.tame_in_place(place, id, tie));
    let ground = &test.world.site(place.0).levels[&place.1].ground;
    let mut lying = ground.values().flatten();
    assert!(lying.any(|item| item.id == Id::for_test(90)));
    let population = &test.world.populations.0[&place];
    let mob = population.mobs.iter().find(|mob| mob.id == id).unwrap();
    assert!(mob.companion().unwrap().gear.is_some(), "a place for tack");
    // Nothing stays in a companion: it falls instead.
    let another = Item::new(Id::for_test(91), ItemKind::Dagger);
    let back = crate::entities::lodge(&mut test.world, place, id, another);
    assert_eq!(back.map(|item| item.id), Some(Id::for_test(91)));
}
