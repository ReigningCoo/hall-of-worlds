//! `client.stride`: holds every model's walk at one point of its stride (for
//! screenshots), or stops animation writing joints so `client.pose` can bend them.
//! See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

use super::Frozen;

pub(super) fn add(app: &mut App) {
    app.add_debug_method("client.stride", stride);
    app.add_debug_method("client.act", super::act_api::act);
    app.add_debug_method("client.gesture", super::gesture_api::gesture);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// How far through the stride, 0 to 1; none to let models walk again.
    phase: Option<f32>,
    /// How fast the frozen walk is, in leg lengths a second (1.5 a walk, from 1.6
    /// four legs trot, 4 a run).
    pace: Option<f32>,
    /// Animation leaves the joints alone (for `client.pose`).
    #[serde(default)]
    off: bool,
}

/// `client.stride {phase?, pace?, off?}`: answers what is now set.
fn stride(In(request): In<Option<Value>>, mut frozen: ResMut<Frozen>) -> BrpResult {
    let asked: Params = params(request)?;
    *frozen = Frozen {
        phase: asked.phase,
        pace: asked.pace,
        off: asked.off,
        act: frozen.act,
    };
    Ok(json!({ "phase": asked.phase, "pace": asked.pace, "off": asked.off }))
}
