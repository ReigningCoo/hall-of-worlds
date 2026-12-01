//! What each stuff of a ranged weapon, its ammunition and its gear looks like.

use bevy::prelude::*;
use shared::item::Quality;
use shared::material::{Category, Material};

use super::super::armour::{colour_of, matte};
use super::super::ring::metal_material;
use super::model::Stuff;

/// The materials a model's stuffs are drawn in.
#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct Palette {
    pub main: Material,
    pub second: Material,
    pub string: Material,
    pub quality: Option<Quality>,
}

impl Palette {
    pub(in crate::item_art) fn new(main: Material, second: Material, string: Material) -> Self {
        Self {
            main,
            second,
            string,
            quality: None,
        }
    }

    pub(in crate::item_art) fn material(&self, stuff: Stuff) -> StandardMaterial {
        match stuff {
            Stuff::Main => look_of(self.main, self.quality),
            Stuff::Second => look_of(self.second, self.quality),
            Stuff::String => look_of(self.string, self.quality),
            Stuff::Metal => metal_material(Material::Iron, self.quality),
            Stuff::Leather => matte(colour_of(Material::Leather), 0.8),
            Stuff::Feather => matte(Color::srgb(0.88, 0.85, 0.78), 0.9),
            Stuff::Dark => matte(Color::srgb(0.16, 0.1, 0.08), 0.45),
            Stuff::Light => matte(Color::srgb(0.88, 0.84, 0.72), 0.55),
        }
    }
}

/// What a material looks like on a ranged weapon or its ammunition: woods in
/// their heartwood's colour, metals as metal, the rest as worn things are.
pub(in crate::item_art) fn look_of(
    material: Material,
    quality: Option<Quality>,
) -> StandardMaterial {
    if material == Material::Lead {
        return StandardMaterial {
            base_color: Color::srgb(0.44, 0.45, 0.48),
            metallic: 0.3,
            perceptual_roughness: 0.65,
            ..default()
        };
    }
    if material.category() == Category::Metal {
        return metal_material(material, quality);
    }
    if let Some(wood) = material.wood() {
        let [red, green, blue] = wood
            .heartwood
            .map(|channel| f32::from(channel) / 255.0 * 0.8);
        return matte(Color::srgb(red, green, blue), 0.7);
    }
    let colour = match material {
        Material::Bamboo => Color::srgb(0.78, 0.68, 0.4),
        Material::Palm => Color::srgb(0.45, 0.32, 0.2),
        Material::Ebony => Color::srgb(0.14, 0.11, 0.1),
        Material::Hickory => Color::srgb(0.62, 0.47, 0.3),
        Material::Juniper => Color::srgb(0.7, 0.45, 0.3),
        Material::Mopane => Color::srgb(0.4, 0.22, 0.14),
        Material::Bone => Color::srgb(0.86, 0.81, 0.67),
        Material::Sinew => Color::srgb(0.7, 0.58, 0.4),
        Material::Gut => Color::srgb(0.82, 0.74, 0.56),
        other => colour_of(other),
    };
    matte(colour, 0.75)
}

/// Sling stones' grey, fired clay's red-brown and a flint point's.
pub(in crate::item_art) const STONE: Color = Color::srgb(0.55, 0.53, 0.5);
pub(in crate::item_art) const CLAY: Color = Color::srgb(0.68, 0.38, 0.24);
