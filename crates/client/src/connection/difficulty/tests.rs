use bevy::ecs::system::RunSystemOnce;
use shared::protocol::{ClientMessage, local_pair};

use super::*;
use crate::common::{Preferences, ServerStatus};
use crate::connection::{ServerConnection, ToServer};

/// What the client asks of a server that has just welcomed it, or been
/// connected to for a while.
fn asked_of(local: bool, welcomed: bool) -> Vec<ClientMessage> {
    let mut world = World::new();
    world.init_resource::<Messages<FromServer>>();
    world.init_resource::<Messages<ToServer>>();
    world.init_resource::<Preferences>();
    world.insert_resource(ServerStatus::Connected);
    world.insert_resource(ServerConnection {
        link: local_pair().0,
        pongs: Default::default(),
        local,
        refusal: Default::default(),
        _embedded: None,
    });
    if welcomed {
        world.write_message(FromServer(
            super::super::welcome_for_test::welcome_for_test(),
        ));
    }
    world.run_system_once(ask_difficulties).unwrap();
    let mut sent = world.resource_mut::<Messages<ToServer>>();
    sent.drain().map(|ToServer(message)| message).collect()
}

/// Whoever runs another server sets what it allows.
#[test]
fn only_the_built_in_server_is_asked() {
    for welcomed in [true, false] {
        assert!(asked_of(false, welcomed).is_empty());
        let asked = asked_of(true, welcomed);
        assert!(matches!(asked[..], [ClientMessage::SetDifficulties(_)]));
    }
}
