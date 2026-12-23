//! The plain white underwear every people has on under whatever they wear: tight shorts,
//! and a short top on women. Only the skin's colour, so nothing fits any differently.

use bevy::prelude::*;
use shared::body::{Layout, Limb, Role};

use super::super::skin::{TailRoot, has_bones, person_tail, upper_bone};
use super::super::{Shaped, Triangle};
use super::cut::Edge;

/// Its colour.
const WHITE: [u8; 3] = [238, 238, 234];
/// Over white feathers or skin, where white would not be seen.
const LINEN: [u8; 3] = [150, 160, 176];
/// The darkest a skin's darkest colour is for that.
const PALE: u8 = 205;

/// The colour of it over a skin of this colour.
pub(in crate::item_art) fn colour_on(skin: [u8; 3]) -> [u8; 3] {
    match skin.iter().all(|c| *c >= PALE) {
        true => LINEN,
        false => WHITE,
    }
}

/// How far down the thigh the shorts reach, and how far from the hips to the waist.
const HEM: f32 = 0.3;
const WAISTBAND: f32 = 0.45;
/// How many times a side is halved to find where an edge crosses it.
const CLOSER: usize = 6;

struct Underwear {
    /// The shorts' hem and waistband.
    shorts: Option<(f32, f32)>,
    top: Option<Top>,
    tail: Option<TailRoot>,
}

struct Top {
    /// The height of its lower edge, under the breast.
    low: f32,
    /// The middle of the neck's opening and how far round that it is.
    neck: (Vec3, f32),
    /// The left upper arm's bone, and how far round it the armhole is.
    arm: (Vec3, Vec3, f32),
}

/// The skin outside the underwear, and under it.
pub(in crate::item_art) fn split(layout: &Layout, skin: Shaped, top: bool) -> (Shaped, Shaped) {
    let worn = Underwear::of(layout, top);
    let mut sides = [Shaped::default(), Shaped::default()];
    for (face, out) in skin.triangles.into_iter().zip(skin.normals) {
        let corners: [Edge; 3] = std::array::from_fn(|at| (face[at], out[at]));
        let covered = corners.map(|(at, _)| worn.outside(at) <= 0.0);
        let odd = (0..3).find(|&at| {
            let (next, last) = (covered[(at + 1) % 3], covered[(at + 2) % 3]);
            covered[at] != next && next == last
        });
        let Some(odd) = odd else {
            add(&mut sides[usize::from(covered[0])], corners);
            continue;
        };
        // The one corner on the other side of the edge than the other two.
        let [a, b, c] = [0, 1, 2].map(|next| corners[(odd + next) % 3]);
        let (ab, ac) = (worn.edge(a, b), worn.edge(a, c));
        add(&mut sides[usize::from(covered[odd])], [a, ab, ac]);
        let others = &mut sides[usize::from(!covered[odd])];
        add(others, [ab, b, c]);
        add(others, [ab, c, ac]);
    }
    sides.into()
}

fn add(to: &mut Shaped, corners: [Edge; 3]) {
    to.triangles.push(corners.map(|(at, _)| at) as Triangle);
    to.normals.push(corners.map(|(_, out)| out));
}

impl Underwear {
    fn of(layout: &Layout, top: bool) -> Self {
        let limb = |which: fn(&Limb) -> bool| {
            (layout.limbs())
                .find(|limb| which(limb) && has_bones(limb) && upper_bone(layout, limb).0.x > 0.0)
        };
        let base = layout.spine.base[1] as f32;
        let shorts = limb(|limb| limb.role == Role::Leg).map(|leg| {
            let (hip, knee) = upper_bone(layout, leg);
            let waist = base + layout.spine.waist.along as f32;
            (hip.lerp(knee, HEM).y, hip.y + (waist - hip.y) * WAISTBAND)
        });
        let arm = limb(|limb| matches!(limb.role, Role::Arm | Role::WingArm)).filter(|_| top);
        let top = arm.map(|arm| {
            let (shoulder, elbow) = upper_bone(layout, arm);
            let thick = arm.bones[0].map_or(0.0, |bone| bone.radius as f32);
            let (chest, neck) = (layout.spine.chest.along, layout.spine.neck_base);
            Top {
                low: base + chest as f32 - (neck - chest) as f32 * 0.4,
                neck: (
                    super::super::neck_root(layout),
                    layout.neck.radius as f32 * 1.7,
                ),
                arm: (shoulder, elbow, thick * 1.08),
            }
        });
        let tail = person_tail(layout);
        Underwear { shorts, top, tail }
    }

    /// How far a point of the skin is outside it, about: below 0 under it.
    fn outside(&self, at: Vec3) -> f32 {
        let at = Vec3::new(at.x.abs(), at.y, at.z);
        let shorts = (self.shorts).map_or(f32::MAX, |(hem, band)| (hem - at.y).max(at.y - band));
        let top = self.top.as_ref().map_or(f32::MAX, |top| {
            let (neck, round) = top.neck;
            let (from, to, armhole) = top.arm;
            let way = to - from;
            let share = ((at - from).dot(way) / way.length_squared().max(1.0)).clamp(0.0, 1.0);
            (top.low - at.y)
                .max(at.y - neck.y)
                .max(round - at.truncate().distance(neck.truncate()))
                .max(armhole - at.distance(from + way * share))
        });
        // Round the root of a tail.
        let tail = (self.tail.as_ref()).map_or(f32::MIN, |tail| tail.thick * 1.5 - tail.off(at));
        shorts.max(tail).min(top)
    }

    /// Where its edge crosses the side between two corners, the same whichever is first.
    fn edge(&self, a: Edge, b: Edge) -> Edge {
        let first = a.0.to_array() < b.0.to_array();
        let (from, to) = if first { (a, b) } else { (b, a) };
        let covered = self.outside(from.0) <= 0.0;
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..CLOSER {
            let share = (low + high) / 2.0;
            match (self.outside(from.0.lerp(to.0, share)) <= 0.0) == covered {
                true => low = share,
                false => high = share,
            }
        }
        let share = (low + high) / 2.0;
        let out = from.1.lerp(to.1, share).normalize_or(from.1);
        (from.0.lerp(to.0, share), out)
    }
}
