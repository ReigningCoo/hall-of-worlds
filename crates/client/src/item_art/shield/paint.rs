//! What is on a shield's face: its pattern laid over the front in the
//! charge's colour (`Stuff::Light`), the field being the front itself
//! (`Stuff::Dark`); studs and embossing on bare faces; a coat of arms' charge.

use bevy::prelude::*;
use shared::armour::shoulders::Charge;
use shared::shield::{Paint, Pattern};

use super::face::Face;
use crate::item_art::ranged::model::{Model, Stuff};

/// Whether the front is painted in the field's colour (else it is bare).
pub(in crate::item_art) fn painted(paint: &Paint) -> bool {
    !matches!(
        paint.pattern,
        Pattern::Bare | Pattern::Studs | Pattern::Embossed | Pattern::Strips
    )
}

/// The pattern over the front.
pub(in crate::item_art) fn paint(model: &mut Model, face: &Face, paint: &Paint) {
    let wide = 1.1;
    let quarter = |model: &mut Model, x: f32, y: f32| {
        let corners = [
            Vec2::ZERO,
            Vec2::new(x, 0.0),
            Vec2::new(x, y),
            Vec2::new(0.0, y),
        ];
        face.patch(model, Stuff::Light, corners.map(|c| c * wide), 0.8);
    };
    match paint.pattern {
        Pattern::Bare | Pattern::Plain | Pattern::Lacquer => {}
        Pattern::Halves => {
            quarter(model, 1.0, 1.0);
            quarter(model, 1.0, -1.0);
        }
        Pattern::Quarters => {
            quarter(model, 1.0, 1.0);
            quarter(model, -1.0, -1.0);
        }
        Pattern::Cross => cross(model, face, 0.14),
        Pattern::SunWheel => {
            face.band(model, Stuff::Light, 0.5, 0.62, 0.8);
            for spoke in 0..6 {
                let angle = spoke as f32 / 6.0 * std::f32::consts::TAU;
                let to = face.edge.out(angle, 0.52);
                face.bar(model, Stuff::Light, face.edge.centre, to, 0.05);
            }
        }
        Pattern::Arms => charge(model, face, paint.heraldry.charge),
        Pattern::Studs => {
            for (out, count) in [(0.35, 8), (0.6, 14), (0.86, 22)] {
                for stud in 0..count {
                    let angle = stud as f32 / count as f32 * std::f32::consts::TAU;
                    let at = face.front(face.edge.out(angle, out), 0.0);
                    let radius = (face.half.min_element() * 0.025).clamp(3.0, 9.0);
                    model.ball(Stuff::Metal, at, Vec3::new(radius, radius, radius * 0.7));
                }
            }
        }
        Pattern::Embossed => {
            face.band(model, Stuff::Main, 0.4, 0.46, 1.5);
            face.band(model, Stuff::Main, 0.7, 0.76, 1.5);
        }
        Pattern::Strips => {
            // Two rows of hide strips threaded down the middle.
            let mut v = -0.8;
            while v < 0.8 {
                for x in [-0.12, 0.12] {
                    let from = Vec2::new(x - 0.07, v);
                    face.bar(model, Stuff::Light, from, from + Vec2::new(0.14, 0.0), 0.03);
                }
                v += 0.12;
            }
        }
    }
}

/// A plain cross over the face, its arm across a little above the middle.
fn cross(model: &mut Model, face: &Face, half: f32) {
    face.bar(
        model,
        Stuff::Light,
        Vec2::new(0.0, -1.1),
        Vec2::new(0.0, 1.1),
        half,
    );
    face.bar(
        model,
        Stuff::Light,
        Vec2::new(-1.1, 0.15),
        Vec2::new(1.1, 0.15),
        half,
    );
}

/// A coat of arms' charge, as an ailette's.
fn charge(model: &mut Model, face: &Face, charge: Charge) {
    let bar = |model: &mut Model, from: (f32, f32), to: (f32, f32), half: f32| {
        face.bar(model, Stuff::Light, from.into(), to.into(), half);
    };
    match charge {
        Charge::Plain => {}
        Charge::Cross => cross(model, face, 0.12),
        Charge::Saltire => {
            bar(model, (-1.1, 1.1), (1.1, -1.1), 0.12);
            bar(model, (1.1, 1.1), (-1.1, -1.1), 0.12);
        }
        Charge::Pale => bar(model, (0.0, -1.1), (0.0, 1.1), 0.3),
        Charge::Fess => bar(model, (-1.1, 0.25), (1.1, 0.25), 0.2),
        Charge::Bend => bar(model, (-1.1, 1.1), (1.1, -1.1), 0.18),
        Charge::Chevron => {
            bar(model, (-1.1, -0.7), (0.0, 0.35), 0.13);
            bar(model, (1.1, -0.7), (0.0, 0.35), 0.13);
        }
    }
}
