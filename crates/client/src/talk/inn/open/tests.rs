use bevy::ecs::system::RunSystemOnce;
use shared::mob::Occupation;
use uuid::Uuid;

use super::*;
use crate::talk::inn::state::{InnTab, InnTalk};

/// The player's panel on Garrick, opened far from where they are now, and the
/// walk back up to him ended.
fn walked_up(reached: bool) -> World {
    let mut world = World::new();
    let garrick = Id(Uuid::from_u128(1));
    world.init_resource::<Messages<Approached>>();
    world.spawn((Player, SpotPosition(Spot::middle_of((20, 5)))));
    world.insert_resource(Asking(Some(Pending {
        mob: garrick,
        reached: false,
        asks: vec![InnAsk::Talk { mob: garrick }],
    })));
    let panel = world.spawn_empty().id();
    world.insert_resource(InnTalks(vec![InnTalk {
        mob: garrick,
        occupation: Occupation::Innkeeper,
        panel,
        opened_at: (5, 5),
        offer: None,
        ended: None,
        refused: None,
        tab: InnTab::Talk,
        rooms_refused: None,
        sold: false,
        dirty: false,
    }]));
    world.write_message(Approached {
        target: garrick,
        reached,
    });
    world.run_system_once(on_approached).unwrap();
    world
}

#[test]
fn walking_up_to_them_keeps_their_panel_open_from_there() {
    for reached in [true, false] {
        let world = walked_up(reached);
        assert_eq!(world.resource::<InnTalks>().0[0].opened_at, (20, 5));
        // What was to be asked is, or is forgotten.
        let asking = world.resource::<Asking>().0.as_ref();
        assert_eq!(
            asking.map(|pending| pending.reached),
            reached.then_some(true)
        );
    }
}
