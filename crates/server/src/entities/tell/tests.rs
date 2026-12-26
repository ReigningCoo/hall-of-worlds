//! Whoever sees a player whose look changes is told of them again, once.

use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::mob::EntityLook;
use shared::protocol::ServerMessage;
use shared::sheet::Trait;

use crate::entities::tests::Two;

/// The players the second player is told of afresh in the next tick.
fn told(two: &mut Two) -> Vec<EntityLook> {
    let [_, second] = two.tick();
    (second.into_iter())
        .filter_map(|answer| match answer {
            ServerMessage::EntitySeen(look) => Some(look),
            _ => None,
        })
        .collect()
}

#[test]
fn a_change_of_kind_gender_or_appearance_is_told_once() {
    let mut two = Two::new();
    assert!(told(&mut two).is_empty(), "nothing has changed");

    two.connections.clients_mut()[0].inventory.creature = CreatureKind::Dwarf;
    let kinds: Vec<_> = told(&mut two).iter().map(|look| look.kind).collect();
    assert_eq!(kinds, [CreatureKind::Dwarf]);
    assert!(told(&mut two).is_empty(), "told once");

    two.connections.clients_mut()[0].sheet.gender = Gender::Female;
    let genders: Vec<_> = told(&mut two).iter().map(|look| look.gender).collect();
    assert_eq!(genders, [Gender::Female]);
    assert!(told(&mut two).is_empty(), "told once");

    let looks = &mut two.connections.clients_mut()[0].sheet.appearance.0;
    looks.insert(Trait::HairColour, 1);
    let looks = told(&mut two);
    assert_eq!(looks.len(), 1);
    assert_eq!(looks[0].appearance.0.get(&Trait::HairColour), Some(&1));
    assert!(told(&mut two).is_empty(), "told once");
}
