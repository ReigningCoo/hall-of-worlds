//! A mill's sails (owner, 2026-12-19): an X of four, each a whip with a
//! lattice of slats and an edge bar, canvas over it, turning round a hub in
//! front of the cone over the door. Only what passes low is drawn: each
//! sail is cut into pieces along its length, faded by how high they are
//! after turning, so the upper sails never show.

use bevy::prelude::*;
use shared::site::BuildingLook;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

use super::super::super::mesh::{Builder, Surface};
use super::super::super::walls::{Layer, Layers, Scene};
use super::super::super::{CELL_SIZE, WALL_HEIGHT};
use super::super::{layer_colour, light_at};
use super::bar::{Bar, Paint, canvas};

/// How far before the eaves the sails turn, how long each is, and how far
/// from the hub its lattice starts, how wide it is.
const SAIL_OUT: f32 = CELL_SIZE * 0.25;
const SAIL_LENGTH: f32 = CELL_SIZE * 3.0;
const LATTICE_FROM: f32 = SAIL_LENGTH * 0.15;
const SAIL_WIDTH: f32 = CELL_SIZE * 0.8;
/// Showing fully up to `SAIL_LOW` (a tip at its lowest), gone by `SAIL_HIGH`.
const SAIL_LOW: f32 = WALL_HEIGHT * 1.1;
const SAIL_HIGH: f32 = SAIL_LOW + SAIL_LENGTH * 0.8;
const HUB_HEIGHT: f32 = SAIL_LOW + SAIL_LENGTH;
/// Pieces along each sail, so the fade can change along it.
const PIECES: usize = 8;
/// The bars' and slats' half widths, and how far apart slats are.
const BAR: f32 = CELL_SIZE * 0.05;
const SLAT: f32 = CELL_SIZE * 0.03;
const SLAT_EVERY: f32 = CELL_SIZE * 0.3;

/// The angle a remembered mill's sails stand still at: an X.
const STILL: f32 = FRAC_PI_4;

/// A seen mill's sails, turned each frame (`turning.rs`) into their own mesh.
#[derive(Clone, Debug)]
pub(in crate::dungeon_map) struct MillSails {
    /// The hub, on the ground's height (sloping land) at the mill.
    pub(in crate::dungeon_map) hub: Vec3,
    pub(in crate::dungeon_map) ground: f32,
    /// The way the mill's door faces.
    pub(in crate::dungeon_map) faces: Vec3,
    /// Their shade and light.
    pub(in crate::dungeon_map) colour: Vec3,
    /// Solid, or see-through when the mill is in the way.
    pub(in crate::dungeon_map) layer: Layer,
    /// The building's id, so mills don't turn in step.
    pub(in crate::dungeon_map) id: u16,
}

/// A mill's sails: drawn still into the remembered town, otherwise kept in
/// `layers.mills` to be turned.
pub(super) fn build_sails(
    layers: &mut Layers,
    scene: &Scene,
    building: &BuildingLook,
    layer: Layer,
    (middle, radius): (Vec3, f32),
) {
    let faces = Vec3::new(building.faces.0 as f32, 0.0, building.faces.1 as f32);
    let front = middle + faces * (radius + SAIL_OUT);
    let low = front + Vec3::Y * SAIL_LOW;
    let colour = match layer {
        Layer::Memory => layer_colour(layer),
        _ => layer_colour(layer) * light_at(scene, low),
    };
    let mut sails = MillSails {
        hub: front + Vec3::Y * HUB_HEIGHT,
        ground: 0.0,
        faces,
        colour,
        layer,
        id: building.id,
    };
    if layer == Layer::Memory {
        // Draped onto the ground with the rest of the building.
        let builder = &mut layers.memory[Surface::TownBlend.index()];
        draw_sails(builder, &sails, STILL);
    } else {
        sails.ground = scene.surface(front);
        sails.hub.y += sails.ground;
        layers.mills.push(sails);
    }
}

/// Draws the four sails turned to `angle` (0: one pointing across, to the
/// door's right).
pub(in crate::dungeon_map) fn draw_sails(builder: &mut Builder, sails: &MillSails, angle: f32) {
    let ground = sails.ground;
    let fade = move |at: Vec3| opacity(at.y - ground);
    let paint = Paint {
        colour: sails.colour,
        fade: &fade,
    };
    let across = Vec3::new(-sails.faces.z, 0.0, sails.faces.x);
    for arm in 0..4 {
        let turn = angle + arm as f32 * FRAC_PI_2;
        let along = across * turn.cos() + Vec3::Y * turn.sin();
        // The lattice trails the whip as it turns.
        let side = Vec3::Y * turn.cos() - across * turn.sin();
        draw_sail(builder, sails, (along, side), &paint);
    }
}

/// One sail, along `along` from the hub, its lattice towards `side`.
fn draw_sail(builder: &mut Builder, sails: &MillSails, (along, side): (Vec3, Vec3), paint: &Paint) {
    let at = |out: f32, over: f32| sails.hub + along * out + side * over;
    let depth = sails.faces;
    // The whip, all the way from the hub.
    let whip = |from: f32, to: f32| Bar {
        from: at(from, 0.0),
        to: at(to, 0.0),
        side: side * BAR,
        depth: depth * BAR,
    };
    whip(0.0, LATTICE_FROM).draw(builder, paint);
    let step = (SAIL_LENGTH - LATTICE_FROM) / PIECES as f32;
    for piece in 0..PIECES {
        let from = LATTICE_FROM + step * piece as f32;
        let to = from + step;
        whip(from, to).draw(builder, paint);
        let edge = Bar {
            from: at(from, SAIL_WIDTH),
            to: at(to, SAIL_WIDTH),
            side: side * BAR,
            depth: depth * BAR,
        };
        edge.draw(builder, paint);
        // Just behind the lattice, so the slats show on it.
        let behind = -depth * BAR;
        let cloth = [
            at(from, 0.0),
            at(to, 0.0),
            at(to, SAIL_WIDTH),
            at(from, SAIL_WIDTH),
        ];
        canvas(builder, cloth.map(|c| c + behind), depth, paint);
    }
    let mut out = LATTICE_FROM + SLAT_EVERY / 2.0;
    while out < SAIL_LENGTH {
        let slat = Bar {
            from: at(out, 0.0),
            to: at(out, SAIL_WIDTH),
            side: along * SLAT,
            depth: depth * SLAT,
        };
        slat.draw(builder, paint);
        out += SLAT_EVERY;
    }
}

/// How much of a sail shows this high over the ground: all at its lowest,
/// none from `SAIL_HIGH` up.
fn opacity(height: f32) -> f32 {
    (1.0 - (height - SAIL_LOW) / (SAIL_HIGH - SAIL_LOW)).clamp(0.0, 1.0)
}
