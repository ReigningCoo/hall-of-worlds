//! Shields' models (shields plan PR 2), built from their rolled form in
//! millimetres with the ranged weapons' kit (`ranged::model`): the face
//! towards +z, its top up. Pictures fit it to its cells in proportion; held,
//! it is on the off arm (`held`); slung on the back and set on the ground
//! (`pose.rs`) for the plan's later PRs.

use bevy::prelude::*;
use shared::armour::shoulders::Tincture;
use shared::item::Quality;
use shared::material::{Category, Material};
use shared::shield::{Facing, Outline, Pattern, Rim, ShieldForm};

use super::Part;
use super::armour::shoulders::colour::tincture;
use super::armour::{colour_of, darker, matte};
use super::held::{Held, Hold};
use super::ranged::fit::Fit;
use super::ranged::model::{self, Model, Stuff};
use super::ranged::stuff::look_of;
use super::ring::metal_material;

// Split into files (`cargo xtask lint` keeps files small).
mod edge;
mod face;
mod fittings;
mod horns;
mod look;
mod paint;
mod pose;

pub use look::ShieldLook;
pub(super) use look::shield_look;
pub use pose::placed_shield_pieces;
pub(super) use pose::slung_on;

/// A shield's model in millimetres, its face's front towards +z and its top
/// up, the middle of its face at the origin. What each stuff is drawn in is
/// `material`'s.
fn build(form: &ShieldForm) -> Model {
    let mut model = Model::default();
    if form.outline() == Outline::Horns {
        horns::horns(&mut model, form);
        return model;
    }
    let face = face::Face::of(form);
    let front = if paint::painted(&form.paint) {
        Stuff::Dark
    } else {
        Stuff::Main
    };
    face.build(&mut model, front, Stuff::Second);
    paint::paint(&mut model, &face, &form.paint);
    fittings::rim(&mut model, form, &face);
    fittings::boss(&mut model, form, &face);
    fittings::grip(&mut model, form, &face);
    fittings::extras(&mut model, form, &face);
    model
}

/// What a face of this material looks like.
fn surface(material: Material, quality: Option<Quality>) -> StandardMaterial {
    match material {
        Material::Feathers => matte(Color::srgb(0.16, 0.5, 0.52), 0.9),
        Material::Parchment => matte(Color::srgb(0.88, 0.8, 0.6), 0.7),
        other => dull(look_of(other, quality)),
    }
}

/// A metal made rougher: a broad flat face of polished metal catches the
/// pictures' light whole and shows white.
fn dull(material: StandardMaterial) -> StandardMaterial {
    if material.metallic < 0.5 {
        return material;
    }
    StandardMaterial {
        metallic: 0.3,
        perceptual_roughness: 0.8,
        reflectance: 0.3,
        ..material
    }
}

/// Lacquer is a colour: black where the field is a metal.
fn lacquer(field: Tincture, quality: Option<Quality>) -> StandardMaterial {
    let colour = match field {
        Tincture::Or | Tincture::Argent => Tincture::Sable,
        other => other,
    };
    StandardMaterial {
        perceptual_roughness: 0.2,
        ..tincture(colour, quality)
    }
}

/// What each stuff is drawn in: `Main` the bare front (its facing, else its
/// main material), `Second` the back and edge, `String` the rim, `Metal`
/// the boss and fittings, `Leather` the grips, `Feather` a wooden staff,
/// `Dark` the paint's field and `Light` its charge (hide strips in a
/// contrasting hide, a lantern's light on a bare face).
fn material(form: &ShieldForm, quality: Option<Quality>) -> impl Fn(Stuff) -> StandardMaterial {
    let form = *form;
    let front = match form.facing {
        Facing::Gesso => Material::Linen,
        facing => facing.material().unwrap_or(form.main),
    };
    let metal = match (form.main.category(), form.facing) {
        (Category::Metal, _) => form.main,
        (_, Facing::Bronze) => Material::Bronze,
        _ => Material::Iron,
    };
    let rim = match form.rim {
        Rim::None => form.main,
        Rim::Rawhide => Material::Rawhide,
        Rim::Leather => Material::Leather,
        Rim::Iron => Material::Iron,
        Rim::Bronze => Material::Bronze,
        Rim::Rattan => Material::Rattan,
    };
    let heraldry = form.paint.heraldry;
    move |stuff| match stuff {
        Stuff::Main => surface(front, quality),
        Stuff::Second => darker(surface(form.main, quality)),
        Stuff::String => surface(rim, quality),
        Stuff::Metal => metal_material(metal, quality),
        Stuff::Leather => matte(colour_of(Material::Leather), 0.8),
        Stuff::Feather => look_of(Material::Ash, quality),
        Stuff::Dark if form.paint.pattern == Pattern::Lacquer => lacquer(heraldry.field, quality),
        Stuff::Dark => dull(tincture(heraldry.field, quality)),
        Stuff::Light => match form.paint.pattern {
            Pattern::Strips => matte(Color::srgb(0.12, 0.09, 0.07), 0.8),
            Pattern::Bare | Pattern::Studs | Pattern::Embossed => StandardMaterial {
                base_color: Color::srgb(1.0, 0.85, 0.5),
                emissive: LinearRgba::rgb(0.6, 0.45, 0.2),
                ..default()
            },
            _ => dull(tincture(heraldry.colour, quality)),
        },
    }
}

/// Where in its model a shield is held: behind its middle.
fn grip_of(form: &ShieldForm) -> Vec3 {
    if form.outline() == Outline::Horns {
        return Vec3::ZERO;
    }
    face::Face::of(form).back(Vec2::ZERO, 28.0)
}

/// A shield held on the off arm, in millimetres (`held`).
pub(super) fn held(look: &ShieldLook, quality: Option<Quality>) -> Held {
    let model = build(&look.form);
    let material = material(&look.form, quality);
    let pieces = model::STUFFS
        .iter()
        .zip(model.triangles)
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| (triangles, material(stuff)))
        .collect();
    Held {
        pieces,
        grip: grip_of(&look.form),
        hold: Hold::Shield,
        left: true,
    }
}

/// A shield's parts for its picture, all placed: kept in proportion.
pub(super) fn shield_parts(
    look: &ShieldLook,
    quality: Option<Quality>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(&look.form);
    let material = material(&look.form, quality);
    super::ranged::parts(&model, look.cells, Fit::Even, material, meshes, materials)
}

#[cfg(test)]
mod tests;
