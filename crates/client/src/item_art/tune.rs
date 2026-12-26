//! TEMPORARY: the look's numbers, set while the game runs, for trying variants.
use bevy::prelude::*;

#[derive(Resource, Clone, Copy, Debug)]
pub(super) struct Tune {
    pub(super) a: Vec4,
    pub(super) b: Vec4,
    /// x how dark inner lines are, y how wide (pixels as asked), z depth step, w crease.
    pub(super) c: Vec4,
    /// x 1 to fill pictures, y the black edge's pixels.
    pub(super) d: Vec4,
}
impl Default for Tune {
    fn default() -> Self {
        Self {
            a: Vec4::new(0.0, 0.03, 1.0, 1.15),
            b: Vec4::new(1.0, 1.0, 1.0, 0.0),
            c: Vec4::new(0.85, 1.0, 1.0, 0.6),
            d: Vec4::new(1.0, 4.0, 0.0, 0.0),
        }
    }
}
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
pub(super) use api::add;

#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod api {
    use super::*;
    use serde::Deserialize;
    use server::debug_api::{AddDebugMethod, BrpResult, Value, json, params};

    #[derive(Deserialize)]
    struct Asked {
        a: Option<[f32; 4]>,
        b: Option<[f32; 4]>,
        c: Option<[f32; 4]>,
        d: Option<[f32; 4]>,
    }
    pub(in crate::item_art) fn add(app: &mut App) {
        app.add_debug_method("tmp.picture_look", set);
    }
    fn set(In(request): In<Option<Value>>, mut tune: ResMut<Tune>) -> BrpResult {
        let asked: Asked = params(request)?;
        let new = |to: &mut Vec4, from: Option<[f32; 4]>| {
            if let Some(from) = from {
                *to = Vec4::from(from);
            }
        };
        new(&mut tune.a, asked.a);
        new(&mut tune.b, asked.b);
        new(&mut tune.c, asked.c);
        new(&mut tune.d, asked.d);
        Ok(json!(format!("{tune:?}")))
    }
}
