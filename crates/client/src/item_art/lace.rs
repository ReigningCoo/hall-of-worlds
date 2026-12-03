//! Leatherwork's parts (leatherwork plan PR 4, `shared::leatherwork::Lace`):
//! a strap, a flat strip of leather doubled back on itself with its end cut
//! to a point and a row of holes, and a leather cord or thong, a coil of
//! round cord with its two ends hanging; each in its leather's colour.
//! Built in millimetres with the weapons' kit (`ranged::model`).

use bevy::prelude::*;
use shared::item::{Item, Quality};
use shared::item_form::ItemForm;
use shared::leatherwork::Lace;
use shared::material::Material;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

/// How a strap or cord looks: which, its leather and its quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LaceLook {
    pub lace: Lace,
    pub leather: Material,
    pub quality: Option<Quality>,
}

impl LaceLook {
    /// A strap's or cord's look; `None` for anything else.
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Lace(form)) = &item.form else {
            return None;
        };
        Some(Self {
            lace: form.lace,
            leather: form.leather,
            quality: item.quality,
        })
    }
}

/// A strap: a strip doubled back, its pointed end with holes along it.
fn strap(model: &mut Model) {
    let (half_wide, half_thick) = (11.0, 2.0);
    // The long side, then round the fold, then the short side back.
    let mut path = vec![(Vec2::new(-90.0, -30.0), half_thick, half_wide)];
    for step in 0..=8 {
        let angle = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * step as f32 / 8.0;
        let at = Vec2::new(70.0 + 30.0 * angle.cos(), 30.0 * angle.sin());
        path.push((at, half_thick, half_wide));
    }
    path.push((Vec2::new(-40.0, 30.0), half_thick, half_wide));
    // The cut point.
    path.push((Vec2::new(-62.0, 30.0), half_thick, 1.0));
    model.slab(Stuff::Main, &path);
    // Holes punched along the upper side, as dark studs.
    for x in [-30.0, -5.0, 20.0] {
        let centre = Vec3::new(x, 30.0, half_wide * 0.2);
        model.ball(Stuff::Dark, centre, Vec3::new(3.5, 3.0, 3.5));
    }
}

/// A cord or thong: a coil of round cord, its ends hanging down.
fn cord(model: &mut Model, thick: f32) {
    for (n, radius) in [44.0, 38.0, 32.0].into_iter().enumerate() {
        let centre = Vec3::new(n as f32 * 3.0, 15.0, n as f32 * thick);
        model.hoop(Stuff::Main, centre, radius, thick, thick);
    }
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(40.0, 0.0), thick),
            (Vec2::new(52.0, -40.0), thick),
            (Vec2::new(46.0, -75.0), thick * 0.8),
        ],
    );
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(-38.0, 5.0), thick),
            (Vec2::new(-50.0, -35.0), thick),
            (Vec2::new(-60.0, -62.0), thick * 0.8),
        ],
    );
}

/// The model of what is shown.
fn build(lace: Lace) -> Model {
    let mut model = Model::default();
    match lace {
        Lace::Strap => strap(&mut model),
        Lace::Cord => cord(&mut model, 3.5),
        Lace::Thong => cord(&mut model, 5.0),
    }
    // Turned a little, so the flat leather catches the light.
    let turn = Quat::from_rotation_x(0.35);
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

/// A strap's or cord's picture (`Look::Lace`), of its leather.
pub(super) fn lace_parts(
    look: &LaceLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(look.lace);
    let mut palette = Palette::new(look.leather, look.leather, look.leather);
    palette.quality = look.quality;
    let material = |stuff: Stuff| match stuff {
        Stuff::Dark => palette.material(Stuff::Dark),
        _ => palette.material(Stuff::Main),
    };
    crate::item_art::ranged::parts(&model, (1, 1), Fit::Even, material, meshes, materials)
}
