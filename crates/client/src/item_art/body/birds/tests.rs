use std::collections::HashMap;

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;

use super::super::Colours;
use super::super::{build, details, skin};
use super::*;
use crate::item_art::hand::Ends;

/// Every bird and the bat, both sexes, grown and young.
fn birds() -> Vec<(String, Layout)> {
    let mut birds = Vec::new();
    for kind in CreatureKind::ALL {
        for gender in [Gender::Male, Gender::Female] {
            for stage in [Stage::Adult, Stage::Young] {
                let layout = Layout::of_stage(kind, gender, stage).filter(skin::flies);
                birds.extend(layout.map(|bird| (format!("{kind:?} {gender:?} {stage:?}"), bird)));
            }
        }
    }
    assert_eq!(birds.len(), 16 * 4);
    birds
}

/// Edges with more faces one way along them than the other.
fn open_edges(piece: &Shaped) -> usize {
    let key = |at: Vec3| (at * 64.0).round().as_ivec3().to_array();
    let mut edges: HashMap<_, i32> = HashMap::new();
    for face in &piece.triangles {
        let [a, b, c] = face.map(key);
        for (a, b) in [(a, b), (b, c), (c, a)] {
            *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    (edges.iter())
        .filter(|((a, b), sum)| a != b && **sum != 0)
        .count()
}

#[test]
fn a_bat_is_not_a_bird() {
    let bat = Layout::of(CreatureKind::Bat).expect("drawn");
    assert!(!skin::is_bird(&bat) && skin::is_bat(&bat));
}

#[test]
fn every_skin_is_closed_and_off_the_ground() {
    for (name, layout) in birds() {
        let skin = Skin::whole(&layout).surface().0;
        assert_eq!(open_edges(&skin), 0, "{name}");
        assert!(skin.corners().all(|at| at.is_finite()), "{name}");
        assert!(skin.corners().all(|at| at.y > 0.0), "{name}");
    }
}

/// Birds come in flocks: under twice what the plainest took when faceted.
#[test]
fn no_bird_takes_too_many_triangles() {
    for (name, layout) in birds() {
        let own = details(&layout, &Colours::PLAIN, &[], &Ends::default());
        let count = build(&layout).triangles.len()
            + own.triangles.len()
            + feathers(&layout).triangles.len();
        assert!((2_000..4_000).contains(&count), "{name}: {count}");
    }
}

/// On both feet, and the shanks begin within the feathers.
#[test]
fn it_stands_on_the_ground() {
    for (name, layout) in birds() {
        let legs = details(&layout, &Colours::PLAIN, &[], &Ends::default());
        let lowest = legs.corners().map(|at| at.y).fold(f32::MAX, f32::min);
        assert!((-1.0..6.0).contains(&lowest), "{name}: {lowest}");
        let skin = Skin::whole(&layout);
        for leg in layout.limbs() {
            let [_, knee, hock, _] = layout.joints(leg)[..] else {
                panic!("{name}");
            };
            let [knee, hock] = [knee, hock].map(|at| Vec3::from(at.map(|v| v as f32)));
            let from = knee.lerp(hock, skin::FEATHERED - 0.25);
            assert!(skin.outside(from) < 0.0, "{name}");
        }
    }
}

/// Folded wings lie on the body: outside its trunk but near it.
#[test]
fn folded_wings_lie_on_the_body() {
    for (name, layout) in birds() {
        let mut bare = layout;
        bare.parts.tail = 0;
        let wings = feathers(&bare);
        assert_eq!(wings.shares.len(), wings.triangles.len(), "{name}");
        let trunk = Skin::of_trunk(&layout).expect("a bird's");
        let half = layout.spine.chest.half.0 as f32;
        for at in wings.corners() {
            let off = trunk.outside(*at) / half;
            assert!((-0.35..1.0).contains(&off), "{name}: {off}");
        }
    }
}

#[test]
fn its_details_and_feathers_have_a_colour_each() {
    for (name, layout) in birds() {
        let own = details(&layout, &Colours::PLAIN, &[], &Ends::default());
        let feathers = feathers(&layout);
        assert!(feathers.corners().all(|at| at.y > 0.0), "{name}");
        for piece in [own, feathers] {
            assert_eq!(piece.colours.len(), piece.triangles.len(), "{name}");
            assert_eq!(piece.normals.len(), piece.triangles.len(), "{name}");
            let normals = piece.normals.iter().flatten();
            assert!(normals.clone().all(|out| out.is_normalized()), "{name}");
        }
    }
}

/// No two kinds are the same bird in other colours: each has a beak of its own.
#[test]
fn every_kind_has_its_own_beak_and_wings() {
    let kinds: Vec<(String, Layout)> = (birds().into_iter())
        .filter(|(name, bird)| name.ends_with("Male Adult") && skin::is_bird(bird))
        .collect();
    for (at, (name, bird)) in kinds.iter().enumerate() {
        for (other, against) in &kinds[at + 1..] {
            let [a, b] = [bird, against].map(Kind::of);
            let beak = |kind: &Kind| [kind.beak.long, kind.beak.deep, kind.beak.hook];
            let wing = |kind: &Kind| [kind.wing.arm, kind.wing.tip, kind.wing.round];
            assert_ne!(beak(a), beak(b), "{name} and {other}");
            assert_ne!(wing(a), wing(b), "{name} and {other}");
        }
    }
}
