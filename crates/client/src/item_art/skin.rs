//! `Skin`: what a vessel's, bottle's or ware's body is drawn in (glass and
//! pottery plan PR 5): its material, and its glass's colour or its glaze
//! (`shared::ware::Finish`). Glass is see-through in its colour, fired clay
//! its body's colour, or glossy in its glaze; anything else as ranged
//! weapons draw their stuffs (woods in their heartwood, metals shining).

use bevy::prelude::*;
use shared::herb::Rgb;
use shared::item::Item;
use shared::item_form::ItemForm;
use shared::material::{Category, Material};
use shared::pottery::Glazing;
use shared::ware::Finish;

use super::ranged::stuff::look_of;

/// A body's material and finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Skin {
    pub material: Material,
    pub finish: Option<Finish>,
}

impl Skin {
    /// A vessel's skin, only when it isn't its kind's usual look (its usual
    /// material, no finish): those keep their own pictures.
    pub fn of_vessel(item: &Item) -> Option<Self> {
        let Some(ItemForm::Vessel(vessel)) = &item.form else {
            return None;
        };
        let skin = Self {
            material: vessel.material(),
            finish: vessel.finish,
        };
        let usual = vessel.material.is_none() && vessel.finish.is_none();
        (!usual).then_some(skin)
    }

    /// A ware's skin (`ItemKind::usual_material`), always: its picture is
    /// drawn in what it is made of.
    pub fn of_ware(item: &Item) -> Option<Self> {
        item.kind.usual_material()?;
        Some(Self {
            material: item.made_of()?,
            finish: item.finish(),
        })
    }
}

/// The plain glass of apparatus: faintly green, half see-through.
const PLAIN_GLASS: [f32; 4] = [0.72, 0.85, 0.8, 0.55];

/// The look of a body of this skin.
pub(super) fn skin_material(skin: Skin) -> StandardMaterial {
    match (skin.material.category(), skin.finish) {
        (_, Some(Finish::Glaze(glazing))) => glazed(glazing),
        (Category::Glass, finish) => glass(finish),
        (Category::Ceramic, _) => unglazed(skin.material),
        _ => look_of(skin.material, None),
    }
}

/// Glass in its colour: the clearer it is, the more see-through.
fn glass(finish: Option<Finish>) -> StandardMaterial {
    let [red, green, blue, alpha] = match finish {
        Some(Finish::Glass(colour)) => {
            let Rgb(red, green, blue) = colour.colour();
            let opaque = f32::from(colour.alpha()) / 255.0;
            [
                f32::from(red) / 255.0,
                f32::from(green) / 255.0,
                f32::from(blue) / 255.0,
                0.5 + 0.5 * opaque,
            ]
        }
        _ => PLAIN_GLASS,
    };
    StandardMaterial {
        base_color: Color::srgba(red, green, blue, alpha),
        alpha_mode: match alpha < 1.0 {
            true => AlphaMode::Blend,
            false => AlphaMode::Opaque,
        },
        perceptual_roughness: 0.08,
        reflectance: 0.6,
        ..default()
    }
}

/// Fired clay with no glaze: its body's colour, dull.
fn unglazed(body: Material) -> StandardMaterial {
    StandardMaterial {
        base_color: clay_colour(body),
        perceptual_roughness: 0.85,
        reflectance: 0.15,
        ..default()
    }
}

/// A fired body's own colour: earthenware terracotta, stoneware grey-buff,
/// porcelain white.
pub(super) fn clay_colour(body: Material) -> Color {
    match body {
        Material::Stoneware => Color::srgb(0.6, 0.56, 0.5),
        Material::Porcelain => Color::srgb(0.92, 0.91, 0.88),
        _ => Color::srgb(0.7, 0.38, 0.24),
    }
}

/// A glaze, glossy.
fn glazed(glazing: Glazing) -> StandardMaterial {
    let (red, green, blue) = glaze_colour(glazing);
    StandardMaterial {
        base_color: Color::srgb(red, green, blue),
        perceptual_roughness: 0.2,
        reflectance: 0.5,
        ..default()
    }
}

/// What each glaze fires to.
pub(super) fn glaze_colour(glazing: Glazing) -> (f32, f32, f32) {
    match glazing {
        Glazing::Lead { green: false } => (0.75, 0.52, 0.2),
        Glazing::Lead { green: true } => (0.3, 0.52, 0.24),
        Glazing::Tin => (0.94, 0.93, 0.89),
        Glazing::Ash => (0.55, 0.55, 0.4),
        Glazing::Salt => (0.62, 0.4, 0.22),
        Glazing::Celadon => (0.6, 0.72, 0.6),
    }
}

#[cfg(test)]
mod tests;
