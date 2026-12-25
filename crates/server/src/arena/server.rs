//! One arena's server: a headless `ServerPlugin` of its own (no saves, no
//! window, dev tools on), ticked one action tick at a time (`TickHold`), with
//! the bots connected over in-process links as an embedded client is.

use bevy::prelude::*;
use shared::id::Id;
use shared::protocol::{CharacterId, ClientLink, ClientMessage, PROTOCOL_VERSION};
use shared::world::WorldSeed;

use crate::clock::TickHold;
use crate::connections::Client;
use crate::{Connections, ServerOptions, ServerPlugin, ServerWorld, ServerWorlds};

/// A running arena server and its bots' ends of their links.
pub(super) struct Server {
    app: App,
    ends: Vec<ClientLink>,
}

impl Server {
    /// A new server of the world with this seed, nobody connected yet.
    pub(super) fn new(seed: u64) -> Self {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_plugins(ServerPlugin {
            world_seed: WorldSeed::new(seed),
            options: ServerOptions {
                dev_tools: true,
                exit_without_host: false,
                pausable: false,
                guests: true,
                all_pois_known: true,
                ..Default::default()
            },
            data: None,
        });
        // The action clock goes by `tick`, never real time.
        app.insert_resource(TickHold {
            held: true,
            steps: 0,
        });
        app.finish();
        app.cleanup();
        Self {
            app,
            ends: Vec::new(),
        }
    }

    /// Connects a bot playing a new character with this id (made when it
    /// first says `Hello`), and returns its number.
    pub(super) fn join(&mut self, id: Id) -> usize {
        let (end, server) = shared::protocol::local_pair();
        let mut connections = self.app.world_mut().resource_mut::<Connections>();
        connections.add_playing(server, CharacterId(id));
        end.send(&ClientMessage::Hello {
            protocol: PROTOCOL_VERSION,
            makes_characters: false,
            difficulty: shared::difficulty::Difficulty::Normal,
        });
        self.ends.push(end);
        self.ends.len() - 1
    }

    /// Bot `bot` says this to the server, read at the next tick.
    pub(super) fn say(&self, bot: usize, message: &ClientMessage) {
        self.ends[bot].send(message);
    }

    /// One action tick: every system the server runs, once. What the server
    /// told the bots is thrown away: they see the world itself.
    pub(super) fn tick(&mut self) {
        self.app.world_mut().resource_mut::<TickHold>().steps = 1;
        self.app.update();
        for end in &self.ends {
            while let Ok(Some(_)) = end.receive() {}
        }
    }

    /// The world the arena is in.
    pub(super) fn world(&self) -> &ServerWorld {
        self.app.world().resource::<ServerWorlds>().home()
    }

    pub(super) fn world_mut(&mut self) -> &mut ServerWorld {
        self.app
            .world_mut()
            .resource_mut::<ServerWorlds>()
            .into_inner()
            .home_mut()
    }

    /// The bots, as the server keeps them, in the order they joined.
    pub(super) fn clients(&self) -> &[Client] {
        self.app.world().resource::<Connections>().arena_clients()
    }

    pub(super) fn clients_mut(&mut self) -> &mut [Client] {
        self.app
            .world_mut()
            .resource_mut::<Connections>()
            .into_inner()
            .arena_clients_mut()
    }
}
