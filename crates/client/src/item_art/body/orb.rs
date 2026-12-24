//! A floating eye: a leathery ball round one great eye, which bulges out of its heavy
//! lids, with a gold iris, a black pupil and red veins in its white, so it shows which
//! way it looks from the front and the sides; and a bunch of nerves trailing behind.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::body::Layout;

use super::details::{outwards, shade};
use super::ovals::{Oval, through};
use super::trunk::Axes;
use super::{Colours, Shaped, Triangle, limb_of};

const WHITE: [u8; 3] = [236, 230, 214];
const VEIN: [u8; 3] = [178, 58, 48];
const RIM: [u8; 3] = [92, 52, 16];
const GOLD: [[u8; 3]; 2] = [[222, 166, 40], [190, 128, 28]];
const INNER: [u8; 3] = [246, 212, 96];
const PUPIL: [u8; 3] = [14, 11, 10];
const GLINT: [u8; 3] = [250, 250, 244];

/// Points round it, from its eye to its back.
const ROUND: usize = 24;
/// The eyeball: how far in front of the ball's middle its own is, and how big, in the
/// ball's half width.
const OUT: f32 = 0.26;
const EYEBALL: f32 = 0.8;
/// How far from its middle its iris, pupil and the pupil's bright edge reach, in degrees.
const IRIS: f32 = 33.0;
const PUPIL_TO: f32 = 15.0;

/// Whether a body is drawn as a floating eye's.
pub(super) fn is_orb(layout: &Layout) -> bool {
    layout.parts.floating && layout.upper.is_none() && layout.frame().is_none()
}

/// The ball's middle, its half width, and the way it looks.
struct Ball {
    middle: Vec3,
    half: f32,
    ahead: Vec3,
    up: Vec3,
}

impl Ball {
    fn of(layout: &Layout) -> Self {
        let axes = Axes::of(layout);
        let half = layout.spine.neck_base as f32 / 2.0;
        Ball {
            middle: axes.at(half),
            half,
            ahead: axes.front,
            up: axes.along,
        }
    }

    /// The way this far off the way it looks, this far round from its left over its top.
    fn way(&self, off: f32, round: f32) -> Vec3 {
        let (sin, cos) = round.sin_cos();
        self.ahead * off.cos() + (Vec3::X * cos + self.up * sin) * off.sin()
    }

    /// Where the lids open to, off the way it looks: wide, and lower above than below.
    fn opening(round: f32) -> f32 {
        let (sin, cos) = round.sin_cos();
        let high = if sin > 0.0 { 40.0_f32 } else { 45.0 };
        (56.0 * cos.abs().powi(2) + high * sin.abs().powi(2)).to_radians()
    }

    /// The hide `along` from the lids' edge (0) to the back (1).
    fn hide(&self, along: f32, round: f32) -> Vec3 {
        let from = Self::opening(round);
        // Close together over the lids.
        let off = from + (PI - from) * along.powf(1.5);
        // Lids as a thick roll, the upper one heavier, with a crease behind.
        let near = ((off - from) / 0.42).min(1.0);
        let heavy = 0.1 + 0.07 * round.sin().max(0.0);
        let lid = heavy * (near * PI).sin() - 0.045 * (1.0 - near).powi(2);
        let crease = -0.035 * (1.0 - ((off - from - 0.5) / 0.14).powi(2)).max(0.0);
        // A little uneven, and drawn out at the back into its nerves.
        let lumps = 0.018 * (3.0 * round + 5.0 * off).sin() * (off * 2.0).sin();
        self.middle + self.way(off, round) * self.half * (0.985 + lid + crease + lumps)
    }

    /// The eyeball, this many degrees off its middle, and this far off it.
    fn eyeball(&self, off: f32, round: f32, raised: f32) -> Vec3 {
        let middle = self.middle + self.ahead * self.half * OUT;
        middle + self.way(off.to_radians(), round) * self.half * (EYEBALL + raised)
    }
}

/// Rings of a surface shaded as one, each cut into two faces a side.
fn rings(
    middle: Vec3,
    point: impl Fn(usize, f32) -> Vec3,
    rows: usize,
    round: usize,
) -> Vec<Triangle> {
    let on = |row: usize, at: usize| point(row, (at % round) as f32 / round as f32 * TAU);
    let mut faces = Vec::new();
    for row in 0..rows {
        for at in 0..round {
            let [a, b] = [at, at + 1].map(|at| on(row, at));
            let [c, d] = [at, at + 1].map(|at| on(row + 1, at));
            faces.extend([[a, c, d], [a, d, b]].map(|face| outwards(face, face[0] - middle)));
        }
    }
    faces.retain(|[a, b, c]| (*b - *a).cross(*c - *a).length_squared() > 0.01);
    faces
}

/// The hide, in the coat's colour.
pub(super) fn build(layout: &Layout) -> Shaped {
    const ROWS: usize = 13;
    let ball = Ball::of(layout);
    let mut hide = Shaped::default();
    hide.add_smooth(rings(
        ball.middle,
        |row, round| ball.hide(row as f32 / ROWS as f32, round),
        ROWS,
        ROUND,
    ));
    let mut others = Vec::new();
    for limb in layout.limbs() {
        limb_of(&mut others, layout, limb);
    }
    hide.add_hard(others);
    hide
}

/// The eye and the nerves, in their own colours.
pub(super) fn details(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let ball = Ball::of(layout);
    let (eye, cut) = (ball.middle + ball.ahead * ball.half * OUT, ROUND);
    let mut add = |faces: Vec<Triangle>, colour| {
        details.add_smooth(faces);
        details.paint(colour);
    };
    // From under the lids to the iris.
    let white = |row: usize, round: f32| ball.eyeball(84.0 - 17.0 * row as f32, round, 0.0);
    add(rings(eye, white, 3, cut), WHITE);
    let edge = [IRIS - 4.0, 0.03];
    let ring = |rows: [[f32; 2]; 2]| {
        let ball = &ball;
        move |row: usize, round: f32| ball.eyeball(rows[row][0], round, rows[row][1])
    };
    add(rings(eye, ring([[IRIS + 0.5, -0.02], edge]), 1, cut), RIM);
    let gold = rings(eye, ring([edge, [PUPIL_TO + 5.0, 0.036]]), 1, cut);
    // Spokes, lighter and darker by turns.
    for (nth, colour) in GOLD.into_iter().enumerate() {
        let spokes = (gold.chunks(2).enumerate()).filter(|(at, _)| at % 2 == nth);
        add(
            spokes.flat_map(|(_, faces)| faces).copied().collect(),
            colour,
        );
    }
    let bright = ring([[PUPIL_TO + 5.0, 0.036], [PUPIL_TO, 0.034]]);
    add(rings(eye, bright, 1, cut), INNER);
    let pupil = |row: usize, round: f32| ball.eyeball([PUPIL_TO, 0.0][row], round, 0.034);
    add(rings(eye, pupil, 1, cut), PUPIL);
    let shine = ball.eyeball(19.0, 2.2, 0.05);
    let side = ball.up.cross(ball.ahead);
    let at = |across: f32, up: f32| shine + (side * across + ball.up * up) * ball.half;
    let glint = [[at(-0.07, -0.05), at(0.06, -0.03), at(0.0, 0.08)]];
    let to_front = glint.map(|face| outwards(face, ball.ahead));
    add(to_front.to_vec(), GLINT);
    add(veins(&ball), VEIN);
    for nerve in nerves(&ball) {
        details.add_painted(nerve, shade(colours.skin, 0.72));
    }
}

/// Crooked red lines in from the lids.
fn veins(ball: &Ball) -> Vec<Triangle> {
    const VEINS: usize = 9;
    let mut faces = Vec::new();
    for vein in 0..VEINS {
        let from = (vein as f32 + 0.35 * (vein as f32 * 2.3).sin()) / VEINS as f32 * TAU;
        let long = if vein % 2 == 0 { 38.5 } else { 45.0 };
        let on = |t: f32, side: f32| {
            let bent = 0.07 * (t * 7.0 + vein as f32 * 1.9).sin();
            let wide = 0.03 * (1.0 - t * 0.8);
            ball.eyeball(66.0 + (long - 66.0) * t, from + bent + side * wide, 0.007)
        };
        for step in 0..3 {
            let [t, next] = [step, step + 1].map(|step| step as f32 / 3.0);
            let (a, b, c, d) = (on(t, 1.0), on(t, -1.0), on(next, 1.0), on(next, -1.0));
            faces.extend([[a, b, d], [a, d, c]].map(|face| outwards(face, ball.ahead)));
        }
    }
    faces
}

/// A bunch of them behind and under it, hanging as it floats.
fn nerves(ball: &Ball) -> Vec<Shaped> {
    // Which way each leaves it (across, up), how long it is and how it curls.
    const NERVES: [[f32; 4]; 5] = [
        [0.0, 0.05, 1.0, 0.0],
        [0.3, -0.2, 0.75, 0.25],
        [-0.28, -0.24, 0.82, -0.3],
        [0.14, -0.5, 0.62, -0.2],
        [-0.16, -0.52, 0.5, 0.2],
    ];
    (NERVES.iter())
        .map(|&[across, up, long, curl]| {
            let out = (Vec3::X * across + ball.up * up - ball.ahead).normalize_or(Vec3::Z);
            let root = ball.middle + out * ball.half * 0.93;
            let at = |t: f32| {
                let hang = -ball.up * t * t * 0.62 + Vec3::X * curl * (t * 3.6).sin() * 0.3;
                root + (out * t * 0.8 + hang) * ball.half * long
            };
            const STEPS: usize = 6;
            let ovals: Vec<Oval> = (0..=STEPS)
                .map(|step| {
                    let t = step as f32 / STEPS as f32;
                    let wide =
                        ball.half * (0.085 * (1.0 - t).powf(0.7) + 0.02) * (0.6 + long * 0.4);
                    let flare = 1.0 + 0.9 * (1.0 - t * 5.0).max(0.0);
                    let along = at(t + 0.05) - at(t - 0.05);
                    Oval::new(at(t), along, ball.up, wide * flare, wide * flare)
                })
                .collect();
            through(&ovals, 6, None, [false, true])
        })
        .collect()
}

#[cfg(test)]
mod tests;
