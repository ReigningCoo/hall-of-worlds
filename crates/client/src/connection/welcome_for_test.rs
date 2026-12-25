//! A welcome as the server sends it, for tests of what starts again with one.

use shared::item::StackLimits;
use shared::protocol::ServerMessage;
use shared::rng::Seed;
use shared::world::{ClockRate, WorldSeed, WorldTime};

pub fn welcome_for_test() -> ServerMessage {
    ServerMessage::Welcome {
        name: "Brin".into(),
        character: None,
        world: shared::protocol::WorldInfo {
            id: WorldSeed::new(7).id(),
            terrain_seed: Seed::new(8),
            world_map_version: 1,
            gates: Vec::new(),
        },
        time: WorldTime::at(5.25, 2.0, ClockRate::NORMAL),
        server_clock: 2.0,
        x: 0,
        y: 0,
        debug_tools: Default::default(),
        can_pause: false,
        stacks: StackLimits::default(),
        role: shared::role::RoleBadge {
            id: Default::default(),
            name: "Player".into(),
            title: None,
        },
        powers: Default::default(),
        shown: Default::default(),
    }
}
