//! What is fixed to a shield's board: the boss, the rim round its edge, the
//! grip behind, and its extras (spikes, a point, prongs, a lantern, a staff).

use bevy::prelude::*;
use shared::shield::{Boss, Extra, Family, Grip, Rim, ShieldForm};

use super::face::Face;
use crate::item_art::ranged::model::{Model, Stuff};

/// The boss's radius in mm: a buckler's is most of it.
fn boss_radius(form: &ShieldForm, face: &Face) -> f32 {
    let share = match form.family() {
        Family::Buckler => 0.42,
        _ => 0.2,
    };
    (face.half.min_element() * share).clamp(25.0, 110.0)
}

/// The boss over the hand, in the middle of the face.
pub(in crate::item_art) fn boss(model: &mut Model, form: &ShieldForm, face: &Face) {
    let radius = boss_radius(form, face);
    let base = face.front(Vec2::ZERO, -1.0);
    let out = Vec3::Z;
    match form.boss {
        Boss::None => {}
        Boss::Domed => model.ball(Stuff::Metal, base, Vec3::new(radius, radius, radius * 0.7)),
        Boss::Conical => {
            model.tube(
                Stuff::Metal,
                &[
                    (base, radius * 1.1),
                    (base + out * radius * 0.3, radius),
                    (base + out * radius * 1.1, 3.0),
                ],
            );
        }
        Boss::Spiked => {
            model.ball(Stuff::Metal, base, Vec3::new(radius, radius, radius * 0.7));
            let top = base + out * radius * 0.6;
            model.cone(Stuff::Metal, top, top + out * radius * 1.2, radius * 0.25);
        }
        Boss::Spindle => {
            // A wooden spine down the face, an iron umbo over its middle.
            face_rod(model, face, Stuff::Second, 0.85, radius * 0.4);
            model.ball(
                Stuff::Metal,
                base,
                Vec3::new(radius * 0.8, radius * 1.1, radius * 0.6),
            );
        }
        Boss::Spine => face_rod(model, face, Stuff::Second, 0.85, radius * 0.3),
    }
}

/// A rod lying down the face's middle, most of its height.
fn face_rod(model: &mut Model, face: &Face, stuff: Stuff, reach: f32, radius: f32) {
    let path: Vec<(Vec3, f32)> = (0..=12)
        .map(|step| {
            let v = (step as f32 / 6.0 - 1.0) * reach;
            let at = face.edge.clamp(Vec2::new(0.0, v), 0.92);
            let taper = if step == 0 || step == 12 { 0.5 } else { 1.0 };
            (face.front(at, -radius * 0.3), radius * taper)
        })
        .collect();
    model.tube(stuff, &path);
}

/// The rim binding the edge.
pub(in crate::item_art) fn rim(model: &mut Model, form: &ShieldForm, face: &Face) {
    let extra = match form.rim {
        Rim::None => return,
        Rim::Iron | Rim::Bronze => 1.5,
        Rim::Rawhide | Rim::Leather => 2.5,
        Rim::Rattan => 5.0,
    };
    let radius = face.thick / 2.0 + extra;
    let mut path: Vec<(Vec3, f32)> = (face.edge.points.iter())
        .map(|&p| (face.front(p, -face.thick / 2.0), radius))
        .collect();
    path.push(path[0]);
    model.tube(Stuff::String, &path);
}

/// The grip behind, and a staff down the back if it has one.
pub(in crate::item_art) fn grip(model: &mut Model, form: &ShieldForm, face: &Face) {
    let staff = form.grip == Grip::Staff || form.extras.has(Extra::Staff);
    if staff {
        let reach = if form.extras.has(Extra::Staff) {
            1.15
        } else {
            0.95
        };
        let [top, bottom] = [reach, -reach].map(|v| face.back(Vec2::new(0.0, v * 0.97), 12.0));
        let foot = if form.extras.has(Extra::Staff) {
            2.0
        } else {
            10.0
        };
        model.tube(
            Stuff::Feather,
            &[(bottom, foot), (bottom + Vec3::Y * 60.0, 11.0), (top, 10.0)],
        );
    }
    let handle = |model: &mut Model, at: Vec2| {
        let centre = face.back(at, 28.0);
        model.bar(
            Stuff::Leather,
            centre - Vec3::X * 55.0,
            centre + Vec3::X * 55.0,
            12.0,
        );
        for side in [-1.0, 1.0] {
            let end = face.back(at + Vec2::new(side * 55.0 / face.half.x, 0.0), 0.0);
            model.bar(Stuff::Leather, end, end - Vec3::Z * 28.0, 8.0);
        }
    };
    match form.grip {
        Grip::Fist | Grip::Handle | Grip::Staff => handle(model, Vec2::ZERO),
        Grip::Enarmes | Grip::Argive => {
            handle(model, Vec2::new(0.0, -0.25));
            handle(model, Vec2::new(0.0, 0.25));
        }
    }
}

/// Spikes, a point, prongs and a lantern.
pub(in crate::item_art) fn extras(model: &mut Model, form: &ShieldForm, face: &Face) {
    let least = face.half.min_element();
    if form.extras.has(Extra::Spike) {
        let length = (least * 0.6).clamp(60.0, 220.0);
        let base = face.front(Vec2::ZERO, boss_lift(form, face));
        model.cone(
            Stuff::Metal,
            base,
            base + Vec3::Z * length,
            (least * 0.06).clamp(6.0, 14.0),
        );
    }
    if form.extras.has(Extra::Point) {
        let way = Vec2::NEG_Y;
        let at = face.front(
            face.edge.out(-std::f32::consts::FRAC_PI_2, 0.98),
            -face.thick / 2.0,
        );
        let tip = at + (way * face.half * 0.15).extend(0.0);
        model.cone(Stuff::Metal, at, tip, 12.0);
    }
    if form.extras.has(Extra::Prongs) {
        for (y, way) in [(1.0, Vec3::Y), (-1.0, Vec3::NEG_Y)] {
            for x in [-0.5, 0.5] {
                let at = face.edge.clamp(Vec2::new(x, y * 1.2), 0.97);
                let base = face.front(at, -face.thick / 2.0);
                let tip = base + (way + Vec3::X * x * 0.6) * face.half.y * 0.18;
                model.cone(Stuff::Metal, base, tip, 9.0);
            }
        }
    }
    if form.extras.has(Extra::Lantern) {
        let at = face.front(Vec2::new(-0.4, 0.45), 30.0);
        model.block(Stuff::Metal, at, Vec3::new(30.0, 40.0, 30.0));
        model.ball(Stuff::Light, at + Vec3::Z * 30.0, Vec3::splat(18.0));
    }
}

/// How far out a spike starts: off the boss, if it has one.
fn boss_lift(form: &ShieldForm, face: &Face) -> f32 {
    match form.boss {
        Boss::None | Boss::Spine | Boss::Spindle => 0.0,
        _ => boss_radius(form, face) * 0.6,
    }
}
