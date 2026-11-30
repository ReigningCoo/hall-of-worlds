//! Crossbows, seen from above with the prod at the top: a stock along the
//! picture (the second part), the prod across its front (the main part) bound on
//! with cord, the string drawn back to the nut, a trigger bar along beneath and,
//! for those spanned by a tool, a stirrup in front. A gastraphetes has a curved
//! rest at its butt for the belly, a repeating crossbow its magazine and lever, a
//! bullet crossbow a doubled string with a pouch, and a slurbow a barrel.

use bevy::prelude::*;
use shared::ranged::{Design, RangedForm, Spanning};

use super::model::{Model, Stuff};

/// Points along each half of the prod.
const STEPS: usize = 10;

/// A crossbow: stock, prod, string, nut, trigger and the rest by design.
pub(super) fn crossbow(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let long = f32::from(form.length);
    let front = long / 2.0;
    let butt = -long / 2.0;
    let span = long * prod_share(form.design) / 2.0;
    let bend = span * 0.22;
    // The stock: thicker towards the butt.
    model.slab(
        Stuff::Second,
        &[
            (Vec2::new(0.0, butt), 26.0, 22.0),
            (Vec2::new(0.0, butt + long * 0.3), 20.0, 20.0),
            (Vec2::new(0.0, front), 16.0, 18.0),
        ],
    );
    // The prod, its middle at the front, its tips bent back.
    let prod_at = front - long * 0.06;
    let prod: Vec<(Vec2, f32, f32)> = (0..=STEPS * 2)
        .map(|step| {
            let t = step as f32 / STEPS as f32 - 1.0;
            let at = Vec2::new(t * span, prod_at - bend * t * t);
            let taper = 1.0 - 0.55 * t.abs();
            (at, 9.0 * taper, 16.0 * taper)
        })
        .collect();
    model.slab(Stuff::Main, &prod);
    model.block(
        Stuff::String,
        Vec3::new(0.0, prod_at, 0.0),
        Vec3::new(22.0, 14.0, 20.0),
    );
    let nut = butt + long * 0.55;
    let tips = [prod[0].0, prod[STEPS * 2].0];
    let middle = Vec2::new(0.0, nut);
    model.rod(
        Stuff::String,
        &[(tips[0], 2.0), (middle, 2.0), (tips[1], 2.0)],
    );
    model.ball(
        Stuff::Light,
        middle.extend(14.0),
        Vec3::new(11.0, 11.0, 8.0),
    );
    // The trigger bar along beneath the stock.
    model.bar(
        Stuff::Metal,
        Vec3::new(9.0, nut - 12.0, -20.0),
        Vec3::new(9.0, butt + long * 0.12, -24.0),
        4.0,
    );
    let tool = form.spanning.unwrap_or(Spanning::Hand);
    if matches!(
        tool,
        Spanning::BeltHook | Spanning::Windlass | Spanning::Cranequin | Spanning::Pulley
    ) {
        stirrup(&mut model, front, long);
    }
    match form.design {
        Design::Gastraphetes => belly_rest(&mut model, butt),
        Design::RepeatingCrossbow => magazine(&mut model, nut, front, long),
        Design::BulletCrossbow => pouch(&mut model, tips, nut),
        Design::Slurbow => model.slab(
            Stuff::Metal,
            &[
                (Vec2::new(0.0, nut), 9.0, 12.0),
                (Vec2::new(0.0, prod_at - 20.0), 9.0, 12.0),
            ],
        ),
        _ => {}
    }
    model
}

/// How wide the prod is against the stock's length.
fn prod_share(design: Design) -> f32 {
    match design {
        Design::RepeatingCrossbow => 0.8,
        Design::Lockbow | Design::LightCrossbow => 0.85,
        Design::Arbalest | Design::HeavyCrossbow => 0.95,
        _ => 0.9,
    }
}

/// An iron stirrup in front, for a foot to hold it down.
fn stirrup(model: &mut Model, front: f32, long: f32) {
    let width = long * 0.09;
    let out = front + long * 0.1;
    model.rod(
        Stuff::Metal,
        &[
            (Vec2::new(-width, front - 10.0), 4.0),
            (Vec2::new(-width, out), 4.0),
            (Vec2::new(width, out), 4.0),
            (Vec2::new(width, front - 10.0), 4.0),
        ],
    );
}

/// A gastraphetes' curved rest at the butt.
fn belly_rest(model: &mut Model, butt: f32) {
    let rest: Vec<(Vec2, f32, f32)> = (0..=8)
        .map(|step| {
            let t = step as f32 / 4.0 - 1.0;
            (Vec2::new(t * 90.0, butt + 30.0 * t * t), 10.0, 20.0)
        })
        .collect();
    model.slab(Stuff::Second, &rest);
}

/// A repeating crossbow's magazine on top and its lever beside.
fn magazine(model: &mut Model, nut: f32, front: f32, long: f32) {
    let middle = (nut + front) / 2.0;
    model.block(
        Stuff::Second,
        Vec3::new(0.0, middle, 30.0),
        Vec3::new(15.0, (front - nut) / 2.0, 14.0),
    );
    model.rod(
        Stuff::Main,
        &[
            (Vec2::new(-24.0, nut - long * 0.25), 8.0),
            (Vec2::new(-20.0, front - long * 0.1), 8.0),
        ],
    );
}

/// A bullet crossbow's two strings and the pouch between them.
fn pouch(model: &mut Model, tips: [Vec2; 2], nut: f32) {
    let middle = Vec2::new(0.0, nut + 30.0);
    model.rod(
        Stuff::String,
        &[(tips[0] + Vec2::Y * 12.0, 1.6), (middle, 1.6)],
    );
    model.rod(
        Stuff::String,
        &[(middle, 1.6), (tips[1] + Vec2::Y * 12.0, 1.6)],
    );
    model.ball(
        Stuff::Leather,
        middle.extend(0.0),
        Vec3::new(18.0, 12.0, 10.0),
    );
}
