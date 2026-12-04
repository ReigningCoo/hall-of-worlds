//! Jewellery's blanks (jewellery plan PR 5): a work piece cast from an ingot
//! (`shared::jewellery::Blank`, on `WorkForm::jewel`), drawn by its blank and
//! metal in the cells of what it becomes: a Ring Blank a plain band, a Chain
//! a loose length of links, a Torc Blank an open bar bent round, a Mount an
//! oval plate with an empty seat and a bail, a Charm a small cast drop with
//! its loop. Built in millimetres with the weapons' kit (`ranged::model`),
//! all of the blank's metal, turned a little to catch the light.

use bevy::prelude::*;
use shared::item::Item;
use shared::jewellery::Blank;
use shared::material::Material;
use std::f32::consts::{FRAC_PI_2, TAU};

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

/// How a jewellery blank looks: which, its metal, and its item's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JewelBlankLook {
    pub blank: Blank,
    pub metal: Material,
    pub cells: (u8, u8),
}

impl JewelBlankLook {
    /// A jewellery work piece's look; `None` for anything else.
    pub fn of(item: &Item) -> Option<Self> {
        let work = item.work()?;
        let shape = work.shape();
        Some(Self {
            blank: work.jewel?,
            metal: work.material,
            cells: (shape.width, shape.height),
        })
    }
}

/// `piece`'s triangles added to `model`, moved by `place`.
fn add_placed(model: &mut Model, piece: Model, place: Transform) {
    for (all, more) in model.triangles.iter_mut().zip(piece.triangles) {
        all.extend(
            more.into_iter()
                .map(|t| t.map(|c| place.transform_point(c))),
        );
    }
}

/// An oval link `long` by `wide` of wire `wire` thick, lying in the plane.
fn link(long: f32, wide: f32, wire: f32) -> Model {
    let mut model = Model::default();
    model.hoop(Stuff::Main, Vec3::ZERO, wide, wire, wire);
    let stretch = Transform::from_scale(Vec3::new(1.0, long / wide, 1.0));
    let mut stretched = Model::default();
    add_placed(&mut stretched, model, stretch);
    stretched
}

/// A ring blank: a plain round band, seen a little from the side.
fn ring_blank(model: &mut Model) {
    let mut band = Model::default();
    band.hoop(Stuff::Main, Vec3::ZERO, 9.5, 1.0, 3.0);
    let tilt = Transform::from_rotation(Quat::from_rotation_x(0.3));
    add_placed(model, band, tilt);
}

/// A chain: links along a loose curve, each turned a quarter from the last.
fn chain(model: &mut Model) {
    let count = 9;
    for at in 0..count {
        let t = at as f32 / (count - 1) as f32;
        let place = Vec3::new((t * TAU).sin() * 14.0, t * 110.0, 0.0);
        let next = Vec3::new(((t + 0.02) * TAU).sin() * 14.0, (t + 0.02) * 110.0, 0.0);
        let lean = (next - place).x.atan2((next - place).y);
        let mut turn = Quat::from_rotation_z(-lean);
        if at % 2 == 1 {
            turn *= Quat::from_rotation_y(FRAC_PI_2);
        }
        let place = Transform::from_translation(place).with_rotation(turn);
        add_placed(model, link(9.0, 5.0, 1.4), place);
    }
}

/// A torc blank: a thick bar bent most of the way round, its two plain
/// ends facing each other across the gap at the front.
fn torc_blank(model: &mut Model) {
    let steps = 20;
    let gap = 0.5;
    let path: Vec<(Vec3, f32)> = (0..=steps)
        .map(|step| {
            let angle = -FRAC_PI_2 + gap + step as f32 / steps as f32 * (TAU - 2.0 * gap);
            let place = Vec3::new(angle.cos() * 65.0, angle.sin() * 60.0, 0.0);
            let end = step == 0 || step == steps;
            (place, if end { 7.0 } else { 5.0 })
        })
        .collect();
    let mut torc = Model::default();
    torc.tube(Stuff::Main, &path);
    add_placed(
        model,
        torc,
        Transform::from_rotation(Quat::from_rotation_x(0.6)),
    );
}

/// A mount: an oval plate with a raised rim round an empty seat, and a bail
/// standing on top for the chain.
fn mount(model: &mut Model) {
    let outline: Vec<Vec2> = (0..16)
        .map(|at| {
            let angle = at as f32 / 16.0 * TAU;
            Vec2::new(angle.cos() * 14.0, angle.sin() * 18.0)
        })
        .collect();
    model.plate(Stuff::Main, &outline, 1.0);
    let rim = link(13.0, 10.0, 1.2);
    add_placed(model, rim, Transform::from_xyz(0.0, 0.0, 1.5));
    model.ball(
        Stuff::Dark,
        Vec3::new(0.0, 0.0, 1.2),
        Vec3::new(8.5, 11.5, 0.3),
    );
    model.hoop(Stuff::Main, Vec3::new(0.0, 23.0, 0.0), 4.0, 1.0, 1.0);
}

/// A charm: a small cast drop, thick in the middle, with a jump ring.
fn charm(model: &mut Model) {
    model.ball(
        Stuff::Main,
        Vec3::new(0.0, -4.0, 0.0),
        Vec3::new(9.0, 12.0, 4.5),
    );
    model.cone(
        Stuff::Main,
        Vec3::new(0.0, 4.0, 0.0),
        Vec3::new(0.0, 12.0, 0.0),
        5.0,
    );
    let mut ring = Model::default();
    ring.hoop(Stuff::Main, Vec3::ZERO, 3.5, 0.8, 0.8);
    let place = Transform::from_xyz(0.0, 16.0, 0.0).with_rotation(Quat::from_rotation_y(1.2));
    add_placed(model, ring, place);
}

/// The model of a blank, turned a little so flat metal catches the light.
pub(super) fn build(blank: Blank) -> Model {
    let mut model = Model::default();
    match blank {
        Blank::RingBlank => ring_blank(&mut model),
        Blank::Chain => chain(&mut model),
        Blank::TorcBlank => torc_blank(&mut model),
        Blank::Mount => mount(&mut model),
        Blank::Charm => charm(&mut model),
    }
    let turn = Quat::from_rotation_y(0.4) * Quat::from_rotation_x(0.35);
    let mut turned = Model::default();
    add_placed(&mut turned, model, Transform::from_rotation(turn));
    turned
}

/// A jewellery blank's picture (`Look::JewelBlank`), all of its metal.
pub(super) fn jewel_blank_parts(
    look: &JewelBlankLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(look.blank);
    let palette = Palette::new(look.metal, look.metal, look.metal);
    let material = |stuff: Stuff| match stuff {
        Stuff::Dark => palette.material(Stuff::Dark),
        _ => palette.material(Stuff::Main),
    };
    crate::item_art::ranged::parts(&model, look.cells, Fit::Even, material, meshes, materials)
}

#[cfg(test)]
mod tests;
