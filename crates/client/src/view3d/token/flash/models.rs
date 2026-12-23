//! Models flashing: every piece bright red for a flash with no place (a spell)
//! or on a model that doesn't have the place; dull red with the place struck
//! bright for a blow (`FlashMaterial`); as usual once the flash is over.

use bevy::prelude::*;

use super::super::model::Usual;
use super::super::{HullMaterials, ModelPart, TokenView, VoidMaterial};
use super::{FlashMaterial, FlashMaterials, TokenFlash};
use crate::common::{ModelMaterial, TokenModel};

/// A model's piece: its usual material and what it is drawn with now.
type Piece = (
    &'static ModelPart,
    Option<&'static MeshMaterial3d<ModelMaterial>>,
    Option<&'static MeshMaterial3d<VoidMaterial>>,
    Option<&'static MeshMaterial3d<FlashMaterial>>,
);

/// What a model's pieces are drawn with this frame.
enum Drawn {
    /// Each piece's own.
    Usual,
    /// All of them bright (`HullMaterials::flash`).
    Red(Handle<ModelMaterial>),
    Struck(Handle<FlashMaterial>),
}

/// Draws a piece with this material of one kind, if it isn't already, or with none
/// of that kind.
fn wear<M: Material>(
    piece: &mut EntityCommands,
    now: Option<&MeshMaterial3d<M>>,
    wanted: Option<&Handle<M>>,
) {
    match wanted {
        None if now.is_some() => {
            piece.remove::<MeshMaterial3d<M>>();
        }
        Some(wanted) if now.is_none_or(|now| now.0 != *wanted) => {
            piece.try_insert(MeshMaterial3d(wanted.clone()));
        }
        _ => {}
    }
}

/// Draws each model as its owner's flash asks, before `flash_tokens` counts the
/// frame off. A piece swapped to another kind of material loses its own and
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
            None => Drawn::Usual,
            Some(flash) => {
                let area = flash
                    .struck
                    .zip(model)
                    .and_then(|(struck, model)| model.0.struck_area(struck.part, struck.side));
                match area {
                    Some(area) => Drawn::Struck(flashes.of(&area, &mut materials)),
                    None => Drawn::Red(hulls.flash.clone()),
                }
            }
        };
        for piece in anchors.get(view.model).into_iter().flatten() {
            let Ok((ModelPart(usual), model, void, struck)) = pieces.get(*piece) else {
                continue;
            };
            let Ok(mut piece) = commands.get_entity(*piece) else {
                continue;
            };
            let (as_model, as_void, as_struck) = match (&drawn, usual) {
                (Drawn::Usual, Usual::Model(own)) => (Some(own), None, None),
                (Drawn::Usual, Usual::Void(stars)) => (None, Some(stars), None),
                (Drawn::Red(red), _) => (Some(red), None, None),
                (Drawn::Struck(place), _) => (None, None, Some(place)),
            };
            wear(&mut piece, model, as_model);
            wear(&mut piece, void, as_void);
            wear(&mut piece, struck, as_struck);
        }
    }
}
