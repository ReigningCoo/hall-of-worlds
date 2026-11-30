//! Bows, braced and standing on end: the grip in the middle (a yumi's a third of
//! the way up), the limbs sweeping back from it towards the string on the left,
//! by profile: straight, reflex (shallower, tips forward), recurve (tips curling
//! forward) or deflex (the grip set back). Composite bows have stiff ears
//! (siyahs) bent forward at the tips; a Holmegaard bow broad flat paddles.

use bevy::prelude::*;
use shared::ranged::{Construction, Design, Profile, RangedForm};

use super::model::{Model, Stuff};

/// Points along each limb.
const STEPS: usize = 14;

/// What sets a bow's outline apart.
struct Shape {
    /// How far the grip stands forward of the tips, as a share of the length.
    depth: f32,
    /// Forward curl at the tips, as a share of the length.
    curl: f32,
    /// How far the grip is set back, as a share of the length.
    set_back: f32,
    /// The share of each limb that is a stiff ear, bent forward.
    ears: f32,
    /// Limbs' thickness and width at the grip, in millimetres.
    thick: f32,
    wide: f32,
    /// Where the grip is, from the bottom (0.5 the middle).
    grip: f32,
}

fn shape_of(form: &RangedForm) -> Shape {
    let composite = matches!(
        form.construction(),
        Some(Construction::Composite | Construction::Metal)
    );
    let mut shape = Shape {
        depth: 0.11,
        curl: 0.0,
        set_back: 0.0,
        ears: if composite { 0.18 } else { 0.0 },
        thick: if composite { 18.0 } else { 26.0 },
        wide: if composite { 30.0 } else { 28.0 },
        grip: 0.5,
    };
    match form.profile.unwrap_or(Profile::Straight) {
        Profile::Straight => {}
        Profile::Reflex => {
            shape.depth = 0.08;
            shape.curl = 0.03;
        }
        Profile::Recurve => {
            shape.depth = 0.09;
            shape.curl = 0.07;
        }
        Profile::Deflex => shape.set_back = 0.035,
    }
    match form.design {
        Design::Flatbow | Design::HolmegaardBow => {
            shape.thick = 16.0;
            shape.wide = 48.0;
        }
        Design::Yumi => shape.grip = 0.36,
        Design::MongolBow | Design::ManchuBow => shape.ears = 0.24,
        Design::TurkishBow | Design::Gakgung => {
            shape.depth = 0.13;
            shape.curl = shape.curl.max(0.08);
        }
        _ => {}
    }
    shape
}

/// Where a point a share `t` (0 at the grip, 1 at a tip) along a limb of this
/// length is, forwards (+x) and up, for a limb going up (`up` 1) or down (-1).
fn limb_point(shape: &Shape, length: f32, t: f32, up: f32) -> Vec2 {
    let reach = if up > 0.0 {
        length * (1.0 - shape.grip)
    } else {
        length * shape.grip
    };
    let ears_from = 1.0 - shape.ears;
    let bent = t.min(ears_from);
    let mut forward = shape.depth * length * (1.0 - bent * bent);
    forward -= shape.set_back * length * (1.0 - t).powi(4);
    let curl = ((t - 0.75) / 0.25).clamp(0.0, 1.0);
    forward += shape.curl * length * curl * curl;
    if t > ears_from {
        // A stiff ear goes on straight, angled forward.
        forward += (t - ears_from) * reach * 0.55;
    }
    Vec2::new(forward, up * reach * t)
}

/// Where the bow is gripped, in the middle of its grip.
pub(super) fn grip(form: &RangedForm) -> Vec2 {
    limb_point(&shape_of(form), f32::from(form.length), 0.0, 1.0)
}

/// A bow: limbs, grip, nocks and string.
pub(super) fn bow(form: &RangedForm) -> Model {
    let mut model = Model::default();
    let length = f32::from(form.length);
    let shape = shape_of(form);
    let mut limbs: [Vec<(Vec2, f32, f32)>; 2] = Default::default();
    for (end, up) in [1.0f32, -1.0].into_iter().enumerate() {
        let path: Vec<(Vec2, f32, f32)> = (0..=STEPS)
            .map(|step| {
                let t = step as f32 / STEPS as f32;
                let taper = 1.0 - 0.6 * t;
                // A Holmegaard bow's limbs narrow into the grip.
                let paddle = match form.design {
                    Design::HolmegaardBow => 0.55 + 0.9 * (t * (1.0 - t) * 4.0).min(1.0) * 0.5,
                    _ => taper,
                };
                let at = limb_point(&shape, length, t, up);
                (at, shape.thick / 2.0 * taper, shape.wide / 2.0 * paddle)
            })
            .collect();
        model.slab(Stuff::Main, &path);
        if shape.ears > 0.0 {
            // The ears' joints wrapped, and a bridge for the string.
            let joint = limb_point(&shape, length, 1.0 - shape.ears, up);
            model.ball(
                Stuff::Dark,
                joint.extend(0.0),
                Vec3::splat(shape.thick * 0.6),
            );
        }
        model.ball(Stuff::Light, path[STEPS].0.extend(0.0), Vec3::splat(6.0));
        limbs[end] = path;
    }
    let grip_half = length * 0.05;
    let grip = limb_point(&shape, length, 0.0, 1.0);
    model.slab(
        Stuff::Leather,
        &[
            (
                grip - Vec2::Y * grip_half,
                shape.thick * 0.62,
                shape.wide * 0.55,
            ),
            (
                grip + Vec2::Y * grip_half,
                shape.thick * 0.62,
                shape.wide * 0.55,
            ),
        ],
    );
    if form.design == Design::Yumi {
        // Rattan bindings in bands along the lacquered limbs.
        for share in [0.2, 0.45, 0.7, 0.9] {
            for up in [1.0, -1.0] {
                let at = limb_point(&shape, length, share, up);
                model.ball(Stuff::Dark, at.extend(0.0), Vec3::new(9.0, 5.0, 10.0));
            }
        }
    }
    model.rod(Stuff::String, &string(&limbs));
    model
}

/// The string: straight between where it leaves each limb (the tips, or where a
/// recurve or an ear begins), lying along the limb from there to the nock.
fn string(limbs: &[Vec<(Vec2, f32, f32)>; 2]) -> Vec<(Vec2, f32)> {
    let mut path = Vec::new();
    for (end, limb) in limbs.iter().enumerate() {
        // Where it leaves the limb: the point furthest back on its outer half.
        let leaves = (STEPS / 2..=STEPS)
            .min_by(|&a, &b| limb[a].0.x.total_cmp(&limb[b].0.x))
            .unwrap_or(STEPS);
        let mut lying: Vec<(Vec2, f32)> = (leaves..=STEPS)
            .map(|at| (limb[at].0 - Vec2::X * (limb[at].1 + 1.5), 1.6))
            .collect();
        if end == 0 {
            lying.reverse();
        }
        path.extend(lying);
    }
    path
}
