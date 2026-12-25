//! Sound effects: any module sends a `common::SoundCue` by dotted key, and
//! this plays what the sound banks (`sounds/banks/*.sounds.ron`, the game's
//! and mods') have for it, or for its nearest parent key, on its channel
//! (Effects, Ambience, Interface). Sounds made on the level are panned and
//! quietened by distance; `SoundLoop` holds one playing round and round.
//! The interface's hooks are `dom`'s. The last cues are
//! kept for the debug API (`client.sounds`) and the debug menu. See
//! `docs/context/client/sfx.md`.

mod ambience;
mod bank;
mod busy;
mod combat;
mod combat_keys;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod doors;
mod files;
mod ground;
mod heard;
mod hearing;
#[cfg(test)]
mod hooks;
#[cfg(test)]
mod hooks_tests;
mod in_sight;
mod items;
mod library;
mod loader;
mod log;
mod loops;
mod news;
mod own_steps;
mod place;
mod play;
mod spells;
mod thunder;
mod traps;

pub use library::SoundKeys;
pub use log::SoundLog;
#[allow(unused_imports)]
pub use loops::SoundLoop;

use bevy::prelude::*;

use crate::common::{SoundCue, SoundHeard};

pub struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<loader::BankAsset>()
            .init_asset_loader::<loader::BankLoader>()
            .add_message::<SoundCue>()
            .add_message::<SoundHeard>()
            .add_message::<crate::common::Footfall>()
            .init_resource::<doors::SeenDoors>()
            .init_resource::<thunder::Rolling>()
            .init_resource::<traps::SeenTraps>()
            .init_resource::<library::Loading>()
            .init_resource::<library::Sounds>()
            .init_resource::<SoundKeys>()
            .init_resource::<SoundLog>()
            .init_resource::<play::Dice>()
            .add_systems(Startup, play::spawn_listener)
            .add_systems(
                Update,
                (
                    (library::load_banks, files::check_files).chain(),
                    own_steps::footsteps,
                    heard::take_heard,
                    news::take_news,
                    combat::take_combat,
                    spells::take_spells,
                    traps::take_traps,
                    busy::take_busy,
                    busy::end_busy,
                    doors::door_sounds,
                    items::item_sounds,
                    thunder::thunder,
                    ambience::weather_loops,
                    ambience::fire_loops,
                ),
            )
            .add_systems(
                Last,
                (
                    play::play_cues,
                    loops::start_loops,
                    loops::stop_loops,
                    loops::follow_loops,
                )
                    .chain(),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod combat_tests;
#[cfg(test)]
mod heard_tests;
#[cfg(test)]
mod hearing_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod world_tests;
