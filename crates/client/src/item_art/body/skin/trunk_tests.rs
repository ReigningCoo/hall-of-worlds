//! What the trunk's skin takes in: humps, tails' roots, wool, dewlaps and udders.

use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;

use super::super::tail::tail_path;
use super::*;

fn body(kind: CreatureKind, gender: Gender) -> Layout {
    Layout::of_stage(kind, gender, Stage::Adult).expect("drawn")
}

/// How high the skin is over the middle of the back at `z`.
fn top(skin: &Shaped, z: f32) -> f32 {
    (skin.corners())
        .filter(|corner| (corner.z - z).abs() < 60.0 && corner.x.abs() < 60.0)
        .map(|corner| corner.y)
        .fold(0.0, f32::max)
}

#[test]
fn humps_stand_as_tall_as_they_say() {
    for (kind, share) in [
        (CreatureKind::Dromedary, 0.5),
        (CreatureKind::BactrianCamel, 0.22),
        (CreatureKind::BactrianCamel, 0.82),
        (CreatureKind::Yak, 0.78),
        (CreatureKind::Bison, 1.0),
    ] {
        let humped = body(kind, Gender::Male);
        let mut flat = humped;
        flat.parts.hump = 0;
        let [_, _, hips] = humped.spine.base;
        let z = hips as f32 + humped.spine.shoulders as f32 * share;
        let rise = top(&build(&humped), z) - top(&build(&flat), z);
        let tall = humped.parts.hump as f32;
        assert!(
            (tall * 0.6..tall * 1.35).contains(&rise),
            "{kind:?}: {rise} of {tall}"
        );
    }
}

#[test]
fn a_tail_grows_out_of_the_rump() {
    for kind in CreatureKind::ALL {
        let Some(layout) = Layout::of(kind).filter(is_animal) else {
            continue;
        };
        if layout.parts.tail <= 0 {
            continue;
        }
        let blend = solids(&layout);
        let [(root, _), rest @ ..] = tail_path(&layout, layout.parts.tail as f32);
        assert!(blend.outside(root) < 0.0, "{kind:?}'s begins outside");
        // By its own round, as a bear's stub is wider than it is long.
        let shows = |(at, thick): &(Vec3, f32)| blend.outside(*at) > -thick;
        assert!(rest.iter().any(shows), "{kind:?}'s never comes out");
    }
}

#[test]
fn wool_dewlaps_and_udders_are_part_of_the_skin() {
    let fuller = |kind, gender, less: fn(&mut Layout)| {
        let layout = body(kind, gender);
        let mut without = layout;
        less(&mut without);
        let (skin, bare) = (build(&layout), solids(&without));
        (skin.corners())
            .map(|corner| bare.outside(*corner))
            .fold(0.0, f32::max)
    };
    let wool = fuller(CreatureKind::Sheep, Gender::Male, |layout| {
        layout.parts.coat_length = 0;
    });
    assert!(wool > 30.0, "{wool}");
    let dewlap = fuller(CreatureKind::Cattle, Gender::Male, |layout| {
        layout.parts.dewlap = 0;
    });
    assert!(dewlap > 60.0, "{dewlap}");
    let udder = fuller(CreatureKind::Goat, Gender::Female, |layout| {
        layout.parts.udder = 0;
    });
    assert!(udder > 30.0, "{udder}");
}
