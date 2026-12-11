//! Lava's crust by the weather (owner, 2026-12-11): lava under the sky (in
//! the wilderness, towns and open-air sites, as daylight counts it) takes
//! its crust share from the rain and warmth at the site's world map place
//! (`weathered.rs`), worked out once a game minute and eased over a few
//! seconds into the lit lava material (at once with Reduce Motion: no
//! growing). Lava elsewhere, remembered lava (its own material) and plain
//! floors keep the look's own share. The material changes only while the
//! share moves.

use bevy::prelude::*;

use super::super::daylight::open_air;
use super::super::mesh::Surface;
use super::super::parts::SurfaceMaterials;
use super::super::sight_lines::SurfaceMaterial;
use super::look::LAVA;
use super::weathered::{crust_share, ease_crust};
use crate::common::{
    CurrentDungeon, CurrentWorld, GameView, Preferences, ServerClock, WorldReturn,
};

/// The smallest change of share worth changing the material for.
const STEP: f32 = 0.002;

/// Lava's crust by the weather.
pub(in crate::dungeon_map) struct CrustPlugin;

impl Plugin for CrustPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeptCrust>()
            .add_systems(Update, update_crust.run_if(in_state(GameView::Dungeon)));
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        super::crust_debug::add(app);
    }
}

/// Weather put in place of the real one (`client.lava_crust`): rain from 0
/// to 1 and °C.
#[derive(Resource, Clone, Copy, Debug)]
pub(in crate::dungeon_map) struct ForcedCrustWeather {
    pub rain: f32,
    pub celsius: f32,
}

/// What `update_crust` keeps between frames, also for `client.lava_crust`.
#[derive(Resource, Default)]
pub(in crate::dungeon_map) struct KeptCrust {
    /// The game minute, place and forcing the share was worked out for.
    worked_out: Option<(i64, i64, i64, bool)>,
    /// The weather then: rain and °C.
    pub weather: (f32, f32),
    /// The share it gives, and the share drawn now, easing towards it
    /// (none yet: taken at once).
    pub wanted: f32,
    pub drawn: Option<f32>,
    /// Whether the weather counts now (lava under the sky, Floor Textures
    /// on).
    pub weathered: bool,
}

/// Whether the level's lava has the sky over it.
pub(in crate::dungeon_map) fn lava_under_sky(dungeon: &CurrentDungeon) -> bool {
    dungeon.is_wilderness() || dungeon.is_town() || open_air(dungeon)
}

/// Every frame: the share wanted (the weather's once a game minute under the
/// sky, else the look's own), and the drawn one eased towards it.
#[allow(clippy::too_many_arguments)]
fn update_crust(
    (clock, time, world, place): (
        Res<ServerClock>,
        Res<Time>,
        Option<Res<CurrentWorld>>,
        Res<WorldReturn>,
    ),
    dungeon: Res<CurrentDungeon>,
    preferences: Res<Preferences>,
    forced: Option<Res<ForcedCrustWeather>>,
    surfaces: Res<SurfaceMaterials>,
    mut materials: ResMut<Assets<SurfaceMaterial>>,
    mut kept: ResMut<KeptCrust>,
) {
    let handle = &surfaces.solid[Surface::Lava.index()];
    let Some(material) = materials.get(handle) else {
        return;
    };
    let weathered = lava_under_sky(&dungeon) && preferences.graphics.floor_textures;
    let easing = weathered && !preferences.graphics.reduce_motion;
    kept.weathered = weathered;
    kept.wanted = LAVA.detail;
    if weathered && let Some(world) = world {
        let (x, y) = (place.0.x, place.0.y);
        let hours = clock.hours();
        let minute = (hours * 60.0).floor() as i64;
        let now = (minute, x, y, forced.is_some());
        if kept
            .worked_out
            .is_some_and(|(_, was_x, was_y, _)| (was_x, was_y) != (x, y))
        {
            // Somewhere else: as it is there at once.
            kept.drawn = None;
        }
        if kept.worked_out != Some(now) || forced.as_ref().is_some_and(|f| f.is_changed()) {
            kept.worked_out = Some(now);
            kept.weather = match forced.as_deref() {
                Some(forced) => (forced.rain, forced.celsius),
                None => {
                    let rain = world.weather.sample(x, y, hours).rain as f32;
                    let climate = world.climate.sample(x, y, world.params.sea_level);
                    (rain, climate.celsius() as f32)
                }
            };
        }
        kept.wanted = crust_share(LAVA.detail, kept.weather.0, kept.weather.1);
    }
    let drawn = match kept.drawn {
        Some(drawn) if easing => ease_crust(drawn, kept.wanted, time.delta_secs()),
        _ => kept.wanted,
    };
    kept.drawn = Some(drawn);
    let now = material.extension.detail();
    let differs = if easing {
        (now - drawn).abs() >= STEP
    } else {
        now != drawn
    };
    if differs && let Some(mut material) = materials.get_mut(handle) {
        material.extension.set_detail(drawn);
    }
}
