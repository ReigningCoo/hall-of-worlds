//! Spells drawn as they happen (magic plan PR 7): missiles as sparkling bolts
//! in flight, Touch as an arc swept in front, Surround as a ring and a dome,
//! Beam as rays, Point as a flash on each one hit, and a shower of sparkles
//! where effects land; and creatures' breath (`breath`); all coloured by the effects they carry (`Look`).
//! From the server's `MissileNews` and `SpellNews`, told to those who see
//! them. Each piece is drawn on its own (`parts::ScenePiece`), and all are
//! taken away on going to another map.

use bevy::prelude::*;

mod bolts;
mod breath;
mod clouds;
mod colours;
mod fade;
mod kit;
mod news;
mod paint;
mod place;
mod rays;
mod sparkles;
mod wheres;

pub(super) use bolts::draw_bolts;
pub(super) use breath::{blow_puffs, breathe_out, face_camera, glow_throats, hang_glows};
pub(super) use fade::fade_fx;
pub(super) use sparkles::drift_sparkles;
pub(super) use wheres::spawn_fx;

/// What spells are drawn from, and what goes on out of the view too: the
/// server's news, taken before anything new is drawn, and pieces kept over
/// their ground. The drawing itself is in the view's own order (`mod.rs`).
pub(super) struct SpellFxPlugin;

impl Plugin for SpellFxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<bolts::DrawnBolts>()
            .init_resource::<breath::BreathsOut>()
            .init_resource::<kit::FxKit>()
            .init_resource::<news::FxQueue>()
            .add_systems(Startup, breath::make_pictures)
            .add_systems(
                PostUpdate,
                breath::keep_to_necks.after(TransformSystems::Propagate),
            )
            .add_systems(
                Update,
                (news::take_news, breath::take_breaths, fade::follow_origin)
                    .chain()
                    .before(spawn_fx),
            );
        #[cfg(feature = "debug-api")]
        breath::debug_api::add(app);
    }
}
