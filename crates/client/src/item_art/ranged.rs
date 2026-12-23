//! Ranged weapons' models (ranged weapons plan PR 3), built from their rolled form
//! in millimetres, then fitted to the cells they take up as blades are; their
//! ammunition, belt holders and spanning tools the same way.

use bevy::prelude::*;
use shared::item::{ItemKind, Quality};
use shared::material::Material;
use shared::ranged::{Ammo, Design, Family};

use super::held::{Held, Hold};
use super::{CAMERA_AT, CAMERA_UP, Part};

// Split into files (`cargo xtask lint` keeps files small).
pub(super) mod ammo;
mod bows;
mod clubs;
mod crossbows;
mod entangling;
pub(super) mod fit;
mod gear;
mod look;
pub(super) mod model;
pub(super) mod stuff;
mod thrown;
mod tubes;

pub use look::{AmmoLook, RangedLook};
pub(super) use look::{ammo_look, ranged_look};
pub(super) use model::Triangle;

use fit::{Fit, fitted};
use model::{Model, Stuff};
use stuff::{CLAY, Palette, STONE, look_of};

/// A weapon's model in millimetres and how it is fitted.
fn build(look: &RangedLook) -> (Model, Fit) {
    let form = &look.form;
    let model = match form.family() {
        Family::Bow => bows::bow(form),
        Family::Crossbow => crossbows::crossbow(form),
        Family::Sling => thrown::sling(form),
        Family::Dart => thrown::dart(form),
        Family::Club => clubs::club(form),
        Family::Boomerang => clubs::boomerang(form),
        Family::Bolas => entangling::bolas(form),
        Family::Net => entangling::net(form),
        Family::Lasso => entangling::lasso(form),
        Family::Blowgun => tubes::blowgun(form),
        Family::SpearThrower => tubes::spear_thrower(form),
    };
    let even = matches!(
        form.family(),
        Family::Boomerang | Family::Bolas | Family::Net | Family::Lasso
    ) || matches!(
        form.design,
        Design::Sling | Design::ThrowingStar | Design::Shuriken | Design::Chakram
    );
    (model, if even { Fit::Even } else { Fit::Long })
}

/// What a weapon's stuffs are drawn in.
fn palette(look: &RangedLook, quality: Option<Quality>) -> Palette {
    let form = &look.form;
    let second = form.second.unwrap_or(match form.family() {
        Family::Crossbow => Material::Ash,
        Family::Blowgun | Family::SpearThrower => Material::Bone,
        _ => form.main,
    });
    let mut palette = match form.family() {
        Family::Bow => Palette::new(form.main, form.main, second),
        _ => Palette::new(form.main, second, Material::Hemp),
    };
    palette.quality = quality;
    palette
}

/// A flat-faced mesh of these triangles.
fn mesh_of(triangles: &[Triangle]) -> Mesh {
    super::blade::mesh_of(triangles)
}

/// The parts of a fitted model, each stuff in its material.
pub(super) fn parts(
    model: &Model,
    cells: (u8, u8),
    fit: Fit,
    material: impl Fn(Stuff) -> StandardMaterial,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let camera = Transform::from_translation(CAMERA_AT).looking_at(Vec3::ZERO, CAMERA_UP);
    let facing = Transform::from_rotation(camera.rotation);
    fitted(model, cells, fit)
        .into_iter()
        .map(|(stuff, triangles)| Part {
            mesh: meshes.add(mesh_of(&triangles)),
            material: materials.add(material(stuff)),
            transform: facing,
        })
        .collect()
}

/// Where a weapon is held, in its model's millimetres, and how; whether in the left hand
/// when it is the only thing held.
pub(super) fn hold_of(look: &RangedLook) -> (Vec2, Hold, bool) {
    let form = &look.form;
    let long = f32::from(form.length);
    let bottom = -long / 2.0;
    match form.family() {
        Family::Bow => (bows::grip(form), Hold::Upright, true),
        Family::Crossbow => (Vec2::new(0.0, bottom + long * 0.3), Hold::Forward, false),
        Family::Sling if form.design == Design::StaffSling => {
            (Vec2::new(0.0, bottom + long * 0.3), Hold::Upright, false)
        }
        Family::Sling => (Vec2::new(-12.0, long / 4.0 + 22.0), Hold::Hanging, false),
        Family::Bolas => (Vec2::ZERO, Hold::Hanging, false),
        Family::Net => (Vec2::new(0.0, 280.0), Hold::Hanging, false),
        Family::Lasso => (Vec2::new(0.0, 245.0), Hold::Hanging, false),
        Family::Blowgun => (Vec2::new(0.0, bottom + long * 0.3), Hold::Upright, false),
        Family::Boomerang => (Vec2::splat(-long * 0.4), Hold::Forward, false),
        Family::Dart if form.design != Design::ThrowingDart && form.design != Design::Plumbata => {
            (Vec2::new(0.0, -long * 0.3), Hold::Forward, false)
        }
        _ => (Vec2::new(0.0, bottom + long * 0.2), Hold::Forward, false),
    }
}

/// A ranged weapon held in a hand, in millimetres (`held`).
pub(super) fn held(look: &RangedLook, quality: Option<Quality>) -> Held {
    let (model, _) = build(look);
    let palette = palette(look, quality);
    let (grip, hold, _) = hold_of(look);
    let pieces = model::STUFFS
        .iter()
        .zip(model.triangles)
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| (triangles, palette.material(stuff)))
        .collect();
    Held {
        pieces,
        grip: grip.extend(0.0),
        hold,
    }
}

/// A ranged weapon's parts, all placed.
pub(super) fn ranged_parts(
    look: &RangedLook,
    quality: Option<Quality>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit) = build(look);
    let palette = palette(look, quality);
    parts(
        &model,
        look.cells,
        fit,
        |stuff| palette.material(stuff),
        meshes,
        materials,
    )
}

/// A piece of ammunition's model, how it is fitted, and what each stuff is
/// drawn in: the shaft in its wood, stone, clay or lead.
fn ammo_build(look: &AmmoLook) -> (Model, Fit, impl Fn(Stuff) -> StandardMaterial) {
    let make = look.form.make;
    let model = ammo::ammo(make);
    let main = look.form.material().unwrap_or(Material::Ash);
    let palette = Palette::new(main, main, Material::Linen);
    let second = match make.ammo {
        Ammo::ClayShot | Ammo::ClayPellet => CLAY,
        Ammo::SpearThrowerDart => STONE.darker(0.15),
        _ => STONE,
    };
    let fit = match make.ammo {
        Ammo::Arrow | Ammo::Bolt | Ammo::BlowgunDart | Ammo::SpearThrowerDart => Fit::Long,
        _ => Fit::Even,
    };
    let material = move |stuff| match stuff {
        Stuff::Second => super::armour::matte(second, 0.85),
        Stuff::Main => look_of(main, None),
        other => palette.material(other),
    };
    (model, fit, material)
}

/// A piece of ammunition's parts.
pub(super) fn ammo_parts(
    look: &AmmoLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit, material) = ammo_build(look);
    parts(&model, look.cells, fit, material, meshes, materials)
}

/// A piece of ammunition in millimetres, point up (+y), with each stuff's
/// material: for drawing it in flight or lying on the ground (`flying.rs`).
pub(super) fn ammo_pieces(look: &AmmoLook) -> Vec<(Vec<Triangle>, StandardMaterial)> {
    let (model, _, material) = ammo_build(look);
    (model::STUFFS.iter().zip(model.triangles))
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| (triangles, material(stuff)))
        .collect()
}

/// A belt holder's or spanning tool's parts.
pub(super) fn gear_parts(
    kind: ItemKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = gear::gear(kind);
    let palette = Palette::new(Material::Leather, Material::Oak, Material::Hemp);
    let cells = gear_cells(kind);
    parts(
        &model,
        cells,
        Fit::Even,
        |stuff| palette.material(stuff),
        meshes,
        materials,
    )
}

/// What a belt holder or spanning tool takes up.
pub(super) fn gear_cells(kind: ItemKind) -> (u8, u8) {
    let shape = kind.def().shape;
    (shape.width, shape.height)
}

/// Whether this kind is drawn by `gear_parts`.
pub(super) fn is_gear(kind: ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Quiver
            | ItemKind::BoltCase
            | ItemKind::ShotPouch
            | ItemKind::BeltHook
            | ItemKind::GoatsFoot
            | ItemKind::Windlass
            | ItemKind::Cranequin
    )
}

#[cfg(test)]
mod tests;
