//! Tack on every beast that may wear it: where the collar goes, that nothing under it
//! shows through, and that baskets hang clear.

use shared::body::Role;
use shared::creature::CreatureKind;

use super::fit::crosses;
use super::strap::Round;
use super::*;
use crate::item_art::body::coat_hair::mane_on;
use crate::item_art::body::skin::Skin;
use crate::item_art::body::{build_coated, neck_curve::NeckCurve};

fn beasts(tack: Tack) -> impl Iterator<Item = (CreatureKind, Layout)> {
    (CreatureKind::ALL.into_iter())
        .filter(move |kind| shared::tack::may_wear(*kind, tack))
        .filter_map(|kind| Some((kind, Layout::of(kind)?)))
}

fn worn(layout: &Layout, tack: Tack) -> Parts {
    let leather = Material::Leather;
    tack_on(layout, &TackForm { tack, leather })
}

/// How far out the last of these faces is this way.
fn furthest(faces: &[Triangle], from: Vec3, way: Vec3) -> Option<f32> {
    (faces.iter())
        .filter_map(|face| crosses(face, from, way))
        .reduce(f32::max)
}

#[test]
fn a_collar_goes_round_the_lower_neck_square_to_it() {
    for (kind, layout) in beasts(Tack::Collar) {
        let parts = worn(&layout, Tack::Collar);
        let (_, _, band) = (parts.0.iter())
            .find(|part| part.1 == Hold::Skin)
            .expect("a band");
        if layout.head.shape.is_none() || layout.parts.slither {
            continue;
        }
        let curve = NeckCurve::of(&layout);
        let up = curve.chin - curve.root;
        let middle = band.iter().flatten().sum::<Vec3>() / (band.len() * 3) as f32;
        let share = curve.share(middle);
        // How far along the neck its points are, the way it goes there: all the same but
        // for its width.
        let way = curve.along(share).normalize();
        let along = |at: &Vec3| (*at - middle).dot(way);
        let places = || band.iter().flatten().map(along);
        let first = places().fold(f32::MAX, f32::min);
        let last = places().fold(f32::MIN, f32::max);
        let across = |at: &Vec3| at.x;
        let wide = band.iter().flatten().map(across).fold(0.0, f32::max);
        assert!(last - first < wide * 0.5, "{kind:?}: {first} to {last}");
        assert!((0.1..0.7).contains(&share), "{kind:?}: {share}");
        // On a long neck, near the trunk.
        assert!(
            up.length() < wide * 5.0 || share < 0.45,
            "{kind:?}: {share}"
        );
    }
}

/// Seen from outside, whichever way out of the body, what is worn is over the skin's
/// own triangles, not only over the shape they follow.
#[test]
fn nothing_shows_through_tack() {
    let mut seen = 0;
    for tack in Tack::ALL {
        for (kind, layout) in beasts(tack) {
            // Legs stand out through any round of an insect's body, and nobody dresses a
            // blob.
            let mut limbs = layout.limbs.iter().flatten().peekable();
            let blob = limbs.peek().is_none() && !layout.parts.slither;
            if blob || limbs.any(|limb| limb.role == Role::JointedLeg) {
                continue;
            }
            let (skin, coat) = build_coated(&layout);
            let mane = Skin::of(&layout).map_or(Vec::new(), |skin| mane_on(&layout, &skin));
            let skin = match tack {
                Tack::Collar => [skin.triangles, mane].concat(),
                _ => [skin.triangles, coat.triangles].concat(),
            };
            let parts = worn(&layout, tack);
            let all: Vec<Triangle> = parts.0.iter().flat_map(|part| part.2.clone()).collect();
            let fit = Fit::of(&layout);
            // A collar in its own plane, which a ray straight out from the trunk cuts
            // across; the rest all along the trunk.
            let rounds = match tack {
                Tack::Collar => vec![collar::place(&fit, &layout)],
                _ => (1..30)
                    .map(|at| Round::trunk(&fit, at as f32 / 30.0))
                    .collect(),
            };
            for (at, round) in rounds.iter().enumerate() {
                for turn in 0..40 {
                    let (sin, cos) = (turn as f32 / 40.0 * std::f32::consts::TAU).sin_cos();
                    let way = round.side * cos + round.under * sin;
                    let (Some(worn), Some(bare)) = (
                        furthest(&all, round.middle, way),
                        furthest(&skin, round.middle, way),
                    ) else {
                        continue;
                    };
                    seen += 1;
                    assert!(
                        worn > bare || worn < bare * 0.5 || bare > worn * 2.0,
                        "{kind:?} {tack:?} at {at} {turn}: {worn} under {bare}"
                    );
                }
            }
        }
    }
    assert!(seen > 10_000, "only {seen}");
}

#[test]
fn baskets_hang_clear_of_the_ground_and_the_legs() {
    for (kind, layout) in beasts(Tack::Belt) {
        let parts = worn(&layout, Tack::Belt);
        let woven = |part: &&(Stuff, Hold, Vec<Triangle>)| part.0 == Stuff::DarkStraw;
        let basket = &parts.0.iter().find(woven).expect("a basket").2;
        let corners = || basket.iter().flatten();
        let low = corners().fold(f32::MAX, |low, at| low.min(at.y));
        assert!(low > 0.0, "{kind:?}: {low}");
        let near = corners().fold(f32::MAX, |near, at| near.min(at.x.abs()));
        let half = Fit::of(&layout).half(0.5).x;
        assert!(near > half * 0.8, "{kind:?}: {near} of {half}");
    }
}

/// Tack is counted apart from the beast's own triangles: few enough for a herd in it.
#[test]
fn tack_stays_cheap() {
    for (tack, most) in [
        (Tack::Collar, 360),
        (Tack::Belt, 1200),
        (Tack::Saddle, 1200),
    ] {
        for (kind, layout) in beasts(tack) {
            let count: usize = worn(&layout, tack).0.iter().map(|part| part.2.len()).sum();
            assert!(count <= most, "{kind:?} {tack:?}: {count}");
        }
    }
}
