//! Bolas, throwing nets and lassos, laid out flat.

use bevy::prelude::*;
use shared::ranged::{Design, RangedForm};

use super::model::{Model, Stuff};

/// Bolas: two to four weights (the main part) on cords (the second) knotted
/// together in the middle, spread out across the picture.
pub(super) fn bolas(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let count = form.count.max(2);
    let cord = 260.0;
    let knot = Vec2::ZERO;
    model.ball(Stuff::Second, knot.extend(0.0), Vec3::splat(10.0));
    for at in 0..count {
        // Spread over the half below, as they would lie dropped.
        let share = if count == 1 {
            0.5
        } else {
            f32::from(at) / f32::from(count - 1)
        };
        let angle = std::f32::consts::PI * (1.05 + 0.9 * share);
        let end = knot + Vec2::from_angle(angle) * Vec2::new(cord * 1.6, cord * 0.5);
        let sag = (knot + end) / 2.0 + Vec2::new(0.0, -25.0);
        model.rod(Stuff::Second, &[(knot, 3.0), (sag, 3.0), (end, 3.0)]);
        model.ball(Stuff::Main, end.extend(0.0), Vec3::splat(32.0));
    }
    model
}

/// A throwing net bundled for throwing: a round of mesh, its cords the main
/// part, with weights (the second) round its edge.
pub(super) fn net(_form: &RangedForm) -> Model {
    let mut model = Model::default();
    let radius = 280.0;
    let lines = 7;
    for at in 0..=lines {
        let across = (at as f32 / lines as f32 * 2.0 - 1.0) * radius * 0.85;
        let reach = (radius * radius - across * across).max(0.0).sqrt();
        let dome =
            |along: f32| 30.0 * (1.0 - (along * along + across * across) / (radius * radius));
        for flip in [false, true] {
            let path: Vec<(Vec3, f32)> = (0..=6)
                .map(|step| {
                    let along = (step as f32 / 6.0 * 2.0 - 1.0) * reach;
                    let point = if flip {
                        Vec3::new(along, across, dome(along))
                    } else {
                        Vec3::new(across, along, dome(along))
                    };
                    (point, 3.0)
                })
                .collect();
            model.tube(Stuff::Main, &path);
        }
    }
    model.hoop(Stuff::Main, Vec3::ZERO, radius, 4.0, 4.0);
    for at in 0..12 {
        let angle = at as f32 / 12.0 * std::f32::consts::TAU;
        let place = Vec2::from_angle(angle) * radius;
        model.ball(
            Stuff::Second,
            place.extend(0.0),
            Vec3::new(14.0, 14.0, 10.0),
        );
    }
    model
}

/// A coiled lasso: loops of rope, slightly apart, the running noose's eye (the
/// honda) on the outermost and a tail end hanging.
pub(super) fn lasso(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let thick = if form.design == Design::Reata {
        4.0
    } else {
        6.0
    };
    for at in 0..5 {
        let offset = Vec3::new(at as f32 * 8.0, -(at as f32) * 6.0, at as f32 * 2.0);
        model.hoop(Stuff::Main, offset, 240.0 - at as f32 * 6.0, thick, thick);
    }
    let eye = Vec3::new(0.0, 245.0, 8.0);
    model.hoop(Stuff::Main, eye, 22.0, thick * 0.8, thick * 0.8);
    let tail_from = Vec2::new(200.0, -150.0);
    model.rod(
        Stuff::Main,
        &[
            (tail_from, thick),
            (tail_from + Vec2::new(40.0, -60.0), thick),
            (tail_from + Vec2::new(30.0, -110.0), thick * 1.2),
        ],
    );
    model
}
