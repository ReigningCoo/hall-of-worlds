use shared::companion::CompanionKind;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::CharacterId;
use shared::rng::Seed;
use shared::vitals::Points;

use super::super::keep_wild_areas;
use super::super::together_tests::{area, at, put, two_down};
use crate::ServerWorld;
use crate::companions::{Rolled, give, keep};
use crate::connections::Client;
use crate::entities::{Harmer, harm_mob};

/// A tick of the areas and then of the companions, as the server does them.
fn tick(clients: &mut [Client], world: &mut ServerWorld) {
    keep_wild_areas(clients, world);
    keep(clients, world);
}

/// Gives a player a wolf, brought beside them and hurt.
fn hurt_wolf(clients: &mut [Client], n: usize, world: &mut ServerWorld) -> Id {
    let rolled = Rolled::new(CreatureKind::Wolf, Seed::new(7));
    let given = (rolled, CompanionKind::Pet, "Rex".to_owned());
    let id = give(&mut clients[n], world, given, None).expect("given");
    tick(clients, world);
    let (place, _) = world.escortee_at(id).expect("beside them");
    let by = Harmer {
        id: Id::for_test(99),
        position: (0, 0),
        kind: CreatureKind::Human,
        member: None,
        struck: None,
        critical: false,
        how: shared::combat::HarmKind::Blow,
    };
    let now = world.action_clock.ticks();
    harm_mob(world, (place, place.1), id, Points::whole(3), by, now).expect("hurt");
    id
}

fn health(world: &ServerWorld, id: Id) -> Points {
    let mut mobs = world.populations.0.values().flat_map(|p| &p.mobs);
    let mob = mobs.find(|mob| mob.id == id).expect("about");
    mob.health(world.action_clock.ticks())
}

#[test]
fn a_hurt_pet_stays_as_it_was_when_two_players_part() {
    for n in 0..2 {
        let (mut clients, mut world) = two_down();
        // Test clients all play the same character: the second, another.
        clients[1].character_id = Some(CharacterId(Id::for_test(1001)));
        let from = at(&clients[0]);
        tick(&mut clients, &mut world);
        let id = hurt_wolf(&mut clients, n, &mut world);
        let before = health(&world, id);
        for blocks in 1..=10 {
            put(&mut clients[1], from, blocks);
            tick(&mut clients, &mut world);
            assert_eq!(health(&world, id), before, "{blocks} blocks along");
        }
        assert_ne!(area(&clients[0]), area(&clients[1]));
        let (place, _) = world.escortee_at(id).expect("with its owner");
        assert_eq!(place.1, area(&clients[n]));
        assert!(world.wilderness.areas.parted.is_empty());
    }
}
