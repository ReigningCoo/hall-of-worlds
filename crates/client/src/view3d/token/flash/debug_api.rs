//! `client.flash`: flashes every token in sight for a while as a blow on one
//! place would, for checking the flash by screenshot. See `docs/context/debug-api.md`.

use bevy::prelude::*;
use serde::Deserialize;
use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};
use shared::body::Side;
use shared::combat::{DamageType, Struck};
use shared::hit_location::PartKind;

use super::super::TokenView;
use super::TokenFlash;

pub(in crate::view3d) fn add(app: &mut App) {
    app.add_debug_method("client.flash", flash);
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Params {
    /// The place struck (`"Forearm"`), or none for the whole (a spell's flash).
    part: Option<PartKind>,
    side: Option<Side>,
    /// How long it lasts (the flash's own 0.1 s if not given).
    seconds: Option<f32>,
    /// A critical hit's flash, which shakes models (`animation`'s shake).
    critical: Option<bool>,
}

/// `client.flash {part?, side?, seconds?, critical?}`: puts a flash on every token's owner,
/// on that place; answers how many.
fn flash(
    In(request): In<Option<Value>>,
    views: Query<&TokenView>,
    mut commands: Commands,
) -> BrpResult {
    let asked: Params = params(request)?;
    let struck = asked.part.map(|part| Struck {
        part,
        side: asked.side,
        damage: DamageType::Cut,
    });
    let mut flash = TokenFlash::at(struck).critical(asked.critical.unwrap_or(false));
    if let Some(seconds) = asked.seconds {
        flash.left = seconds;
    }
    let mut count = 0;
    for view in &views {
        if let Ok(mut owner) = commands.get_entity(view.owner) {
            owner.try_insert(flash);
            count += 1;
        }
    }
    Ok(json!({ "flashed": count }))
}
