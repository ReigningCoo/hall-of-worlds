//! Models flashing: every piece bright red for a flash with no place (a spell)
//! or on a model that doesn't have the place; dull red with the place struck
//! bright for a blow (`FlashMaterial`); as usual once the flash is over.

use bevy::prelude::*;

use super::super::{HullMaterials, ModelPart, TokenView};
use super::{FlashMaterial, FlashMaterials, TokenFlash};
use crate::common::{ModelMaterial, TokenModel};

/// A model's piece: its usual material and what it is drawn with now.
type Piece = (
    &'static ModelPart,
    Option<&'static MeshMaterial3d<ModelMaterial>>,
    Option<&'static MeshMaterial3d<FlashMaterial>>,
);

/// What a model's pieces are drawn with this frame.
enum Drawn {
    /// Each piece's own, or all of them `HullMaterials::flash`.
    Model(Option<Handle<ModelMaterial>>),
    Struck(Handle<FlashMaterial>),
}

/// Draws each model as its owner's flash asks, before `flash_tokens` counts the
/// frame off. A piece swapped to a `FlashMaterial` loses its `ModelMaterial` and
/// gets it back after.
#[allow(clippy::too_many_arguments)]
pub fn flash_models(
    mut commands: Commands,
    owners: Query<(Option<&TokenFlash>, Option<&TokenModel>)>,
    views: Query<&TokenView>,
    anchors: Query<&Children>,
    pieces: Query<Piece>,
    hulls: Res<HullMaterials>,
    mut flashes: ResMut<FlashMaterials>,
    mut materials: ResMut<Assets<FlashMaterial>>,
) {
    for view in &views {
        let Ok((flash, model)) = owners.get(view.owner) else {
            continue;
        };
        let drawn = match flash.filter(|flash| flash.red()) {
            None => Drawn::Model(None),
            Some(flash) => {
                let area = flash
                    .struck
                    .zip(model)
                    .and_then(|(struck, model)| model.0.struck_area(struck.part, struck.side));
                match area {
                    Some(area) => Drawn::Struck(flashes.of(&area, &mut materials)),
                    None => Drawn::Model(Some(hulls.flash.clone())),
                }
            }
        };
        for piece in anchors.get(view.model).into_iter().flatten() {
            let Ok((usual, now, struck)) = pieces.get(*piece) else {
                continue;
            };
            let Ok(mut piece) = commands.get_entity(*piece) else {
                continue;
            };
            match &drawn {
                Drawn::Model(red) => {
                    let wanted = red.clone().unwrap_or_else(|| usual.0.clone());
                    if struck.is_some() {
                        piece.remove::<MeshMaterial3d<FlashMaterial>>();
                    }
                    if now.is_none_or(|now| now.0 != wanted) {
                        piece.try_insert(MeshMaterial3d(wanted));
                    }
                }
                Drawn::Struck(wanted) => {
                    if now.is_some() {
                        piece.remove::<MeshMaterial3d<ModelMaterial>>();
                    }
                    if struck.is_none_or(|now| now.0 != *wanted) {
                        piece.try_insert(MeshMaterial3d(wanted.clone()));
                    }
                }
            }
        }
    }
}
