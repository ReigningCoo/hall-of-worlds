//! A tortoise's shell (`shared::body::Coat::Shell`): a dome of plates with grooves
//! between them, five along the middle of the back, four down each side of those and a
//! ring of small ones round the rim, and flat underneath. Each plate rises a little to
//! its middle, which is pale on one with pale plates.

use bevy::prelude::*;
use shared::body::{Layout, RINGS};

use super::super::details::{outwards, shade};
use super::super::trunk::{Axes, middle_of};
use super::super::{Colours, Shaped, Triangle, coat_colour};

/// How far round from the front each seam of the rim is on the left, in degrees: every
/// plate beside the middle ones ends at two.
const SEAMS: [f32; 13] = [
    0.0, 17.0, 34.0, 50.0, 64.0, 77.0, 90.0, 103.0, 116.0, 130.0, 146.0, 163.0, 180.0,
];
/// Where the rim's plates begin, in the shell's half sizes.
const RIM: f32 = 0.9;
/// Along the middle plates, front to back: their widest places and the seams between.
const WIDEST: [f32; 5] = [0.6, 0.307, 0.0, -0.307, -0.6];
const BETWEEN: [f32; 4] = [0.46, 0.155, -0.155, -0.46];
/// Half as wide as they are there.
const WIDE: (f32, f32) = (0.32, 0.2);

/// Where it is: the middle of its rim, and its half width, height and half length.
struct Dome {
    middle: Vec3,
    half: Vec3,
    /// How far down its flat underside is.
    under: f32,
}

impl Dome {
    fn of(layout: &Layout) -> Self {
        let axes = Axes::of(layout);
        let rings = &layout.spine.rings;
        let (rear, front) = (
            middle_of(&axes, &rings[0]),
            middle_of(&axes, &rings[RINGS - 1]),
        );
        let widest = rings.iter().map(|ring| ring.half).max().unwrap_or(1) as f32;
        let middle = middle_of(&axes, &rings[RINGS / 2]);
        let deep = (rings[RINGS / 2].belly + rings[RINGS / 2].back) as f32 / 2.0;
        let long = (front.z - rear.z) / 2.0;
        let rim = middle.y - deep * 0.3;
        Dome {
            middle: Vec3::new(0.0, rim, (front.z + rear.z) / 2.0),
            half: Vec3::new(
                widest * 1.46,
                middle.y + deep + layout.parts.coat_length as f32 * 0.7 - rim,
                long * 1.45,
            ),
            under: deep * 0.5,
        }
    }

    /// A place on it from its middle, `lift` millimetres off it.
    fn at(&self, on: Vec2, lift: f32) -> Vec3 {
        let out = on.length().min(1.0);
        let rise = (1.0 - out.powf(2.5)).max(0.0).powf(0.6);
        let at = Vec3::new(on.x, rise, on.y);
        let way = Vec3::new(on.x, 0.35 + rise * 0.6, on.y).normalize_or(Vec3::Y);
        self.middle + at * self.half + way * lift
    }

    /// A seam's place on the rim's inner edge, on either side.
    fn seam(&self, at: usize, side: f32, out: f32) -> Vec2 {
        let (sin, cos) = SEAMS[at].to_radians().sin_cos();
        Vec2::new(sin * side, cos) * out
    }
}

/// The ball it is in, for telling what moves with it.
pub(in crate::item_art::body) fn room(layout: &Layout) -> (Vec3, Vec3) {
    let dome = Dome::of(layout);
    let half = dome.half * Vec3::new(1.03, 1.06, 1.03);
    (dome.middle, half)
}

/// Its triangles by colour: the grooves, the plates and their middles.
#[derive(Default)]
struct Plates {
    grooves: Vec<Triangle>,
    plates: Vec<Triangle>,
    middles: Vec<Triangle>,
}

impl Plates {
    /// One with these corners in turn, its middle part this share of it.
    fn add(&mut self, dome: &Dome, corners: &[Vec2], inner: f32) {
        let middle = corners.iter().sum::<Vec2>() / corners.len() as f32;
        let lift = dome.half.y * 0.045;
        let ring = |share: f32, lift: f32| -> Vec<Vec3> {
            (corners.iter())
                .map(|corner| dome.at(corner.lerp(middle, share), lift))
                .collect()
        };
        let (seam, edge) = (ring(0.0, 0.0), ring(0.1, lift));
        let within = ring(1.0 - inner, lift * 1.6);
        let top = dome.at(middle, lift * 1.9);
        // Which way round its corners go, seen from above.
        let area: f32 = (0..corners.len())
            .map(|at| corners[at].perp_dot(corners[(at + 1) % corners.len()]))
            .sum();
        let facing = |[a, b, c]: Triangle| if area < 0.0 { [a, b, c] } else { [a, c, b] };
        for at in 0..corners.len() {
            let next = (at + 1) % corners.len();
            let quad = |of: &mut Vec<Triangle>, a: &[Vec3], b: &[Vec3]| {
                of.push(facing([a[at], a[next], b[next]]));
                of.push(facing([a[at], b[next], b[at]]));
            };
            quad(&mut self.grooves, &seam, &edge);
            if inner > 0.0 {
                quad(&mut self.plates, &edge, &within);
                (self.middles).push(facing([within[at], within[next], top]));
            } else {
                (self.plates).push(facing([edge[at], edge[next], top]));
            }
        }
    }
}

/// All of its triangles.
pub(super) fn faces(layout: &Layout) -> Vec<Triangle> {
    let dome = Dome::of(layout);
    let Plates {
        grooves,
        plates,
        middles,
    } = plates(&dome);
    [grooves, plates, middles, underneath(&dome)].concat()
}

pub(super) fn build(details: &mut Shaped, layout: &Layout, colours: &Colours) {
    let dome = Dome::of(layout);
    let plates = plates(&dome);
    let coat = coat_colour(layout, colours);
    let pale = colours.marks.filter(|marks| marks.rosettes);
    let middle = pale.map_or(shade(coat, 0.84), |marks| marks.colour);
    details.add_smooth(plates.grooves);
    details.paint(shade(coat, 0.42));
    details.add_smooth(plates.plates);
    details.paint(coat);
    details.add_smooth(plates.middles);
    details.paint(middle);
    details.add_smooth(underneath(&dome));
    details.paint(coat.map(|part| part + (215 - part.min(215)) / 5));
}

/// The five along the back, the first and last reaching down to the rim.
fn middle_plates(plates: &mut Plates, dome: &Dome) {
    let (wide, narrow) = WIDE;
    let at = Vec2::new;
    for plate in 1..4 {
        let (front, on, back) = (BETWEEN[plate - 1], WIDEST[plate], BETWEEN[plate]);
        let corners = [
            at(narrow, front),
            at(wide, on),
            at(narrow, back),
            at(-narrow, back),
            at(-wide, on),
            at(-narrow, front),
        ];
        plates.add(dome, &corners, 0.42);
    }
    for (seams, plate, between) in [([2, 1, 0], 0, 0), ([10, 11, 12], 4, 3)] {
        let side = |side: f32| {
            let [a, b, _] = seams.map(|seam| dome.seam(seam, side, RIM));
            [
                at(narrow * side, BETWEEN[between]),
                at(wide * side, WIDEST[plate]),
                a,
                b,
            ]
        };
        let mut corners = side(1.0).to_vec();
        corners.push(dome.seam(seams[2], 1.0, RIM));
        corners.extend(side(-1.0).into_iter().rev());
        plates.add(dome, &corners, 0.42);
    }
}

/// From the rim in under it to the flat plate it lies on.
fn underneath(dome: &Dome) -> Vec<Triangle> {
    const LEVELS: [(f32, f32); 3] = [(1.0, 0.0), (0.93, 0.3), (0.72, 1.0)];
    let round: Vec<Vec2> = (0..SEAMS.len() * 2 - 2)
        .map(|at| match at < SEAMS.len() {
            true => dome.seam(at, 1.0, 1.0),
            false => dome.seam(SEAMS.len() * 2 - 2 - at, -1.0, 1.0),
        })
        .collect();
    let at = |(out, down): (f32, f32), on: Vec2| {
        let on = on * out;
        dome.middle + Vec3::new(on.x, 0.0, on.y) * dome.half - Vec3::Y * dome.under * down
    };
    let mut under = Vec::new();
    for (place, a) in round.iter().enumerate() {
        let b = round[(place + 1) % round.len()];
        let out = Vec3::new(a.x, -0.5, a.y);
        for pair in LEVELS.windows(2) {
            let [p, q, r, s] = [
                at(pair[0], *a),
                at(pair[0], b),
                at(pair[1], b),
                at(pair[1], *a),
            ];
            under.push(outwards([p, q, r], out));
            under.push(outwards([p, r, s], out));
        }
        let last = LEVELS[2];
        under.push(outwards(
            [at(last, *a), at(last, b), at(last, Vec2::ZERO)],
            Vec3::NEG_Y,
        ));
    }
    under
}

fn plates(dome: &Dome) -> Plates {
    let mut plates = Plates::default();
    middle_plates(&mut plates, dome);
    for side in [1.0, -1.0] {
        for plate in 0..4 {
            let (wide, narrow) = WIDE;
            let first = 2 + plate * 2;
            let corners = [
                Vec2::new(wide * side, WIDEST[plate]),
                Vec2::new(narrow * side, BETWEEN[plate]),
                Vec2::new(wide * side, WIDEST[plate + 1]),
                dome.seam(first + 2, side, RIM),
                dome.seam(first + 1, side, RIM),
                dome.seam(first, side, RIM),
            ];
            plates.add(dome, &corners, 0.42);
        }
        for seam in 0..SEAMS.len() - 1 {
            let corners = [
                dome.seam(seam, side, RIM),
                dome.seam(seam + 1, side, RIM),
                dome.seam(seam + 1, side, 1.0),
                dome.seam(seam, side, 1.0),
            ];
            plates.add(dome, &corners, 0.0);
        }
    }
    plates
}
