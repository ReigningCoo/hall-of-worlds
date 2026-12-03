//! Smiths' blanks (smithing plan PR 10): a work piece shaped from an ingot
//! (`shared::smithing::Blank`), drawn by its blank and metal in the cells of
//! what it becomes: a blade's rough bar with its tang, a sheet, a coil of
//! rings, a few scales, a head's lump with its eye, or a bar. Built in
//! millimetres with the weapons' kit (`ranged::model`). Other work pieces
//! (Woodwork's) have no picture yet.

use bevy::prelude::*;
use shared::item::Item;
use shared::material::Material;
use shared::smithing::Blank;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

/// How a blank looks: which, its metal, and its item's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlankLook {
    pub blank: Blank,
    pub metal: Material,
    pub cells: (u8, u8),
}

impl BlankLook {
    /// A smith's work piece's look; `None` for anything else.
    pub fn of(item: &Item) -> Option<Self> {
        let work = item.work()?;
        let shape = work.shape();
        Some(Self {
            blank: Blank::of_piece(work)?,
            metal: work.material,
            cells: (shape.width, shape.height),
        })
    }
}

fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// A flat plate from `outline` moved by `offset`.
fn plate_at(model: &mut Model, stuff: Stuff, outline: &[Vec2], half: f32, offset: Vec3) {
    let mut piece = Model::default();
    piece.plate(stuff, outline, half);
    for (all, more) in model.triangles.iter_mut().zip(piece.triangles) {
        all.extend(more.into_iter().map(|t| t.map(|corner| corner + offset)));
    }
}

/// The model of a blank, and how it is fitted.
pub(super) fn build(blank: Blank) -> (Model, Fit) {
    let mut model = Model::default();
    let fit = match blank {
        Blank::Blade => {
            // The tang, then the blade tapering to its point.
            model.slab(
                Stuff::Main,
                &[
                    (at(0.0, 0.0), 5.0, 4.0),
                    (at(0.0, 120.0), 6.0, 4.0),
                    (at(0.0, 126.0), 20.0, 4.5),
                    (at(0.0, 680.0), 17.0, 3.5),
                    (at(0.0, 800.0), 2.0, 2.0),
                ],
            );
            Fit::Long
        }
        Blank::Sheet => {
            let outline = [
                at(-150.0, -110.0),
                at(150.0, -110.0),
                at(150.0, 110.0),
                at(-150.0, 110.0),
            ];
            plate_at(&mut model, Stuff::Main, &outline, 2.0, Vec3::ZERO);
            Fit::Even
        }
        Blank::Rings => {
            // A coil of wire, its turns running away to the right.
            for turn in 0..9 {
                let turn = turn as f32;
                let centre = Vec3::new(turn * 9.0 - 36.0, 0.0, -turn * 6.0);
                model.hoop(Stuff::Main, centre, 60.0, 2.5, 2.5);
            }
            Fit::Even
        }
        Blank::Scale => {
            // Scales in two overlapping rows, each with its lacing holes.
            let scale = [
                at(-20.0, 30.0),
                at(20.0, 30.0),
                at(20.0, -15.0),
                at(0.0, -32.0),
                at(-20.0, -15.0),
            ];
            for (row, y, z) in [(0.0, 30.0, 0.0), (1.0, -10.0, 4.0)] {
                for column in -1..=1 {
                    let x = column as f32 * 42.0 + row * 21.0;
                    plate_at(&mut model, Stuff::Main, &scale, 1.5, Vec3::new(x, y, z));
                    for side in [-8.0, 8.0] {
                        model.ball(
                            Stuff::Dark,
                            Vec3::new(x + side, y + 20.0, z + 1.6),
                            Vec3::new(3.0, 3.0, 0.5),
                        );
                    }
                }
            }
            Fit::Even
        }
        Blank::Head => {
            model.block(
                Stuff::Main,
                Vec3::new(10.0, 0.0, 0.0),
                Vec3::new(70.0, 38.0, 28.0),
            );
            model.ball(
                Stuff::Main,
                Vec3::new(-62.0, 0.0, 0.0),
                Vec3::new(38.0, 46.0, 32.0),
            );
            // The eye punched through it.
            model.block(
                Stuff::Dark,
                Vec3::new(-62.0, 0.0, 30.0),
                Vec3::new(12.0, 18.0, 4.0),
            );
            Fit::Even
        }
        Blank::Bar => {
            model.block(
                Stuff::Main,
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(16.0, 220.0, 14.0),
            );
            Fit::Long
        }
    };
    // Turned a little, so flat metal catches the light rather than glaring
    // white.
    let turn = Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.35);
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    (model, fit)
}

/// A blank's picture (`Look::Blank`), all of its metal.
pub(super) fn blank_parts(
    look: &BlankLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let (model, fit) = build(look.blank);
    let palette = Palette::new(look.metal, look.metal, look.metal);
    let material = |stuff: Stuff| match stuff {
        Stuff::Dark => palette.material(Stuff::Dark),
        _ => palette.material(Stuff::Main),
    };
    crate::item_art::ranged::parts(&model, look.cells, fit, material, meshes, materials)
}

#[cfg(test)]
mod tests;
