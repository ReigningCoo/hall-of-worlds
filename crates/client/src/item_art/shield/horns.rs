//! A madu: two antelope horns joined base to base, pointing up and down,
//! with crossbars where they meet, a small round guard over the hand and
//! steel tips.

use bevy::prelude::*;
use shared::shield::{Extra, ShieldForm};

use crate::item_art::ranged::model::{Model, Stuff};

pub(in crate::item_art) fn horns(model: &mut Model, form: &ShieldForm) {
    let half = f32::from(form.height) * 5.0;
    let thick = (f32::from(form.width) * 1.2).clamp(12.0, 24.0);
    for (way, side) in [(1.0, 1.0), (-1.0, -1.0)] {
        // Each horn sits a little to one side and curves back to the middle.
        let path: Vec<(Vec3, f32)> = (0..=10)
            .map(|step| {
                let t = step as f32 / 10.0;
                let x = side * thick * (1.0 - t) * 0.9
                    + side * (t * std::f32::consts::PI).sin() * thick * 0.6;
                (
                    Vec3::new(x, way * (t * half - thick), 0.0),
                    thick * (1.0 - t * 0.85),
                )
            })
            .collect();
        model.tube(Stuff::Main, &path);
        if form.extras.has(Extra::Horns) {
            let tip = path[path.len() - 1].0;
            model.cone(
                Stuff::Metal,
                tip - Vec3::Y * way * 20.0,
                tip + Vec3::Y * way * 60.0,
                thick * 0.3,
            );
        }
    }
    for y in [-thick * 1.5, thick * 1.5] {
        let at = Vec3::new(0.0, y, 0.0);
        model.bar(
            Stuff::Leather,
            at - Vec3::X * thick * 2.2,
            at + Vec3::X * thick * 2.2,
            5.0,
        );
    }
    let guard = thick * 2.4;
    model.ball(
        Stuff::Leather,
        Vec3::Z * thick * 0.6,
        Vec3::new(guard, guard, guard * 0.3),
    );
}
