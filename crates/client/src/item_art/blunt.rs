//! Blunt weapons' models (blunt weapons plan PR 5), built from their rolled
//! form in millimetres with the ranged weapons' kit (`ranged::model`), head
//! up, then fitted to the cells they take up as ranged weapons are; and held
//! in a hand on creature models (`held`).

use bevy::prelude::*;
use shared::blunt::{BluntForm, Build, Decoration, Head};
use shared::item::Quality;
use shared::material::Material;

use super::held::{Held, Hold};
use super::ranged::fit::Fit;
use super::ranged::model::{self, Model, Stuff};
use super::ranged::stuff::Palette;
use super::{Part, armour::matte};

// Split into files (`cargo xtask lint` keeps files small).
mod clubs;
mod fists;
mod flails;
mod haft;
mod hammers;
mod look;
mod maces;
mod shapes;
mod sticks;
mod whips;

pub use look::BluntLook;
pub(super) use look::blunt_look;

/// A weapon's model in millimetres, its butt at y = 0 and its head up, and
/// how it is fitted to its picture.
fn build(form: &BluntForm) -> (Model, Fit) {
    let mut model = Model::default();
    match form.build {
        Build::Shaft => sticks::stick(&mut model, form),
        Build::Thickened => clubs::club(&mut model, form),
        Build::Top => {
            let handle = f32::from(form.handle).max(100.0);
            haft::haft(&mut model, form, Stuff::Second, 0.0, handle);
            maces::top_head(&mut model, form, handle);
        }
        Build::Side => hammers::hammer(&mut model, form),
        Build::Joined => flails::flail(&mut model, form),
        Build::Cord => flails::cord(&mut model, form),
        Build::Lash => whips::whip(&mut model, form),
        Build::Hand => fists::fist(&mut model, form),
    }
    let fit = match form.build {
        Build::Hand | Build::Cord | Build::Lash => Fit::Even,
        _ => Fit::Long,
    };
    (model, fit)
}

/// What each stuff is drawn in: the head in its material, the haft in its
/// own, cords in hemp; blackened wood soot-black.
fn material(form: &BluntForm, quality: Option<Quality>) -> impl Fn(Stuff) -> StandardMaterial {
    let mut palette = Palette::new(form.head_material, form.haft_material, Material::Hemp);
    palette.quality = quality;
    let blackened = form.decoration == Decoration::Blackened;
    move |stuff| match stuff {
        Stuff::Main | Stuff::Second if blackened => matte(Color::srgb(0.1, 0.08, 0.07), 0.5),
        other => palette.material(other),
    }
}

/// Where in its model a weapon is held, and how.
fn hold_of(form: &BluntForm) -> (Vec2, Hold) {
    let handle = f32::from(form.handle);
    let long = handle + f32::from(form.head);
    match (form.build, form.head_kind) {
        (Build::Hand, _) => (Vec2::new(0.0, -20.0), Hold::Forward),
        (Build::Cord, _) => (Vec2::new(0.0, 70.0), Hold::Hanging),
        (Build::Lash, _) => (Vec2::new(0.0, handle * 0.3), Hold::Hanging),
        (Build::Joined, _) => (Vec2::new(0.0, handle * 0.3), Hold::Upright),
        (Build::Shaft, Head::SideHandle) => (Vec2::new(110.0, handle * 0.8), Hold::Forward),
        (Build::Shaft, Head::Hook | Head::Prongs) => (Vec2::new(0.0, handle * 0.12), Hold::Forward),
        (Build::Shaft, _) if handle > 1300.0 => (Vec2::new(0.0, handle * 0.4), Hold::Upright),
        _ if long > 1300.0 => (Vec2::new(0.0, handle * 0.35), Hold::Upright),
        _ => (Vec2::new(0.0, (handle * 0.25).min(120.0)), Hold::Forward),
    }
}

/// A blunt weapon held in a hand, in millimetres (`held`).
pub(super) fn held(look: &BluntLook, quality: Option<Quality>) -> Held {
    let (model, _) = build(&look.form);
    let material = material(&look.form, quality);
    let (grip, hold) = hold_of(&look.form);
    let pieces = model::STUFFS
        .iter()
        .zip(model.triangles)
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| (triangles, material(stuff)))
        .collect();
    Held {
        pieces,
        grip: grip.extend(0.0),
        hold,
        left: false,
    }
}

/// A blunt weapon's parts, all placed.
pub(super) fn blunt_parts(
    look: &BluntLook,
    quality: Option<Quality>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit) = build(&look.form);
    let material = material(&look.form, quality);
    super::ranged::parts(&model, look.cells, fit, material, meshes, materials)
}

#[cfg(test)]
mod tests;
