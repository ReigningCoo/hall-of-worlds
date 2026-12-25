//! What is kept of trades when logging in, and when only changing place.

use bevy::prelude::*;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::protocol::{ServerMessage, TradeNews};
use shared::rng::Seed;
use shared::trade::{Received, TradingSetting};
use shared::world::{ClockRate, WorldSeed, WorldTime};

use super::server::read_server;
use super::state::TradeWindow;
use crate::common::{TradeSetting, Trading};
use crate::connection::{FromServer, ToServer};
use crate::inventory::{Carried, OpenCharacter};
use crate::notices::Notify;

/// The window's systems with something in the receive box and trading off.
fn with_a_full_box() -> App {
    let mut app = App::new();
    app.init_resource::<TradeWindow>()
        .init_resource::<Trading>()
        .init_resource::<TradeSetting>()
        .insert_resource(Carried(Default::default()))
        .add_message::<FromServer>()
        .add_message::<ToServer>()
        .add_message::<OpenCharacter>()
        .add_message::<Notify>()
        .add_systems(Update, read_server);
    let sword = Item::new(Id::for_test(7), ItemKind::Sword);
    hear(
        &mut app,
        ServerMessage::Trade(TradeNews::Received(Received { items: vec![sword] })),
    );
    hear(
        &mut app,
        ServerMessage::Trade(TradeNews::Setting(TradingSetting::Never)),
    );
    assert!(app.world().resource::<TradeWindow>().receiving());
    let told = app.world().resource::<Messages<Notify>>();
    assert!(!told.is_empty(), "the window is closed: a notice says so");
    app
}

fn hear(app: &mut App, message: ServerMessage) {
    app.world_mut().write_message(FromServer(message));
    app.update();
}

fn welcome() -> ServerMessage {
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

#[test]
fn logging_in_forgets_the_last_characters_receive_box_and_setting() {
    let mut app = with_a_full_box();
    hear(&mut app, welcome());
    assert!(!app.world().resource::<TradeWindow>().receiving());
    let setting = app.world().resource::<TradeSetting>().0;
    assert_eq!(setting, TradingSetting::default());
}
