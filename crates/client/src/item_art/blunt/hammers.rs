//! Heads across the haft (`Build::Side`): hammer faces flat, crowned or split,
//! mallets' blocks, picks in front, and what is behind them (beaks, spikes,
//! peens, claws, wedges, a second pick, an adze).

use bevy::prelude::*;
use shared::blunt::{Back, BluntForm, Face, Head};

use super::super::ranged::model::{Model, Stuff};
use super::haft::{haft, haft_radius};
use super::maces::top_spike;
use super::shapes::radius_of;

/// A hammer or pick from y = 0 (its butt) to its top, its face to the right.
pub(super) fn hammer(model: &mut Model, form: &BluntForm) {
    let handle = f32::from(form.handle).max(150.0);
    let head = f32::from(form.head).max(50.0);
    let grip = haft_radius(form);
    let radius = radius_of(form.girth).max(grip * 1.1);
    let high = (radius * 2.0).max(grip * 2.6);
    let y = handle - high / 2.0;
    haft(model, form, Stuff::Second, 0.0, handle);
    // The socket round the haft, standing a little above and below the head.
    let socket = Vec3::new(grip * 1.25, high * 0.55, grip * 1.25);
    model.block(Stuff::Main, Vec3::new(0.0, y, 0.0), socket);
    let (front, back) = match form.back {
        Back::None => (head / 2.0, head / 2.0),
        _ => (head * 0.45, head * 0.55),
    };
    let at = Vec3::new(0.0, y, 0.0);
    match form.head_kind {
        Head::Pick => pick(model, at, front, radius, 1.0),
        Head::Block => {
            let block = Vec3::new(head / 2.0, radius * 1.2, radius * 1.2);
            model.block(Stuff::Main, at, block);
        }
        _ => {
            face(model, form.face, at, front, radius, 1.0);
            if form.back == Back::None {
                face(model, form.face, at, back, radius, -1.0);
            }
        }
    }
    behind(model, form.back, at, back, radius);
    top_spike(model, form.top, handle + high * 0.15, grip);
}

/// A hammer face out to one side (`side` 1 right, −1 left), `reach` long.
fn face(model: &mut Model, face: Face, at: Vec3, reach: f32, radius: f32, side: f32) {
    let end = at + Vec3::X * side * reach;
    let neck = [(at, radius * 0.7), (end - Vec3::X * side * 12.0, radius)];
    model.tube(Stuff::Main, &neck);
    let plate = [
        (end - Vec3::X * side * 14.0, radius * 1.05),
        (end, radius * 1.05),
    ];
    model.tube(Stuff::Main, &plate);
    match face {
        Face::Crowned => {
            let dome = Vec3::new(8.0, radius, radius);
            model.ball(Stuff::Main, end, dome);
        }
        Face::Split => {
            for (y, z) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let from = end + Vec3::new(0.0, y, z) * radius * 0.45;
                model.cone(
                    Stuff::Main,
                    from,
                    from + Vec3::X * side * 12.0,
                    radius * 0.4,
                );
            }
        }
        Face::Flat | Face::None => {}
    }
}

/// A pick or beak out to one side, curving down to its point.
fn pick(model: &mut Model, at: Vec3, reach: f32, radius: f32, side: f32) {
    let path = [
        (at, radius * 0.8),
        (
            at + Vec3::new(side * reach * 0.5, -reach * 0.06, 0.0),
            radius * 0.55,
        ),
        (
            at + Vec3::new(side * reach * 0.85, -reach * 0.2, 0.0),
            radius * 0.3,
        ),
        (at + Vec3::new(side * reach, -reach * 0.35, 0.0), 0.5),
    ];
    model.tube(Stuff::Main, &path);
}

/// What is behind the head, to the left.
fn behind(model: &mut Model, back: Back, at: Vec3, reach: f32, radius: f32) {
    let end = at - Vec3::X * reach;
    match back {
        Back::None => {}
        Back::Beak | Back::Pick => pick(model, at, reach, radius, -1.0),
        Back::Spike => model.cone(Stuff::Main, at, end, radius * 0.6),
        Back::Peen => face(model, Face::Flat, at, reach * 0.6, radius * 0.6, -1.0),
        Back::Claw => {
            for z in [-1.0, 1.0] {
                let path = [
                    (at + Vec3::Z * z * radius * 0.3, radius * 0.5),
                    (
                        end + Vec3::new(reach * 0.2, -reach * 0.2, z * radius * 0.35),
                        radius * 0.3,
                    ),
                    (end + Vec3::new(0.0, -reach * 0.45, z * radius * 0.35), 0.5),
                ];
                model.tube(Stuff::Main, &path);
            }
        }
        Back::Wedge | Back::Adze => {
            let wide = if back == Back::Adze { 1.8 } else { 1.0 };
            let outline = [
                Vec2::new(at.x, at.y - radius * 0.8),
                Vec2::new(end.x, at.y - radius * wide),
                Vec2::new(end.x, at.y + radius * wide),
                Vec2::new(at.x, at.y + radius * 0.8),
            ];
            model.plate(Stuff::Main, &outline, radius * 0.45);
        }
    }
}
