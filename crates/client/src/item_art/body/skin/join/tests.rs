use shared::body::Layout;
use shared::creature::CreatureKind;

use super::*;

const TAURS: [CreatureKind; 3] = [
    CreatureKind::Centaur,
    CreatureKind::Drider,
    CreatureKind::ScorpionMan,
];

#[test]
fn a_taurs_coat_goes_all_round_its_waist_outside_its_skin_and_inside_its_clothes() {
    for kind in TAURS {
        let layout = Layout::of(kind).unwrap();
        let upper = layout.upper_body().unwrap();
        let (skin, clothes) = (Skin::person(&upper), Torso::plain(&upper));
        let z = upper.spine.base[2] as f32;
        // Which of 24 ways round the waist the coat lies just off the skin in, where
        // whatever is worn covers its edge.
        let mut ways = [false; COLUMNS * 2];
        for at in taur_join(&layout).triangles.into_iter().flatten() {
            let off = skin.outside(at);
            if (0.0..OFF * 2.0).contains(&off) && clothes.outside(at) < 12.0 {
                let round = at.x.atan2(at.z - z) / (2.0 * PI) + 0.5;
                ways[(round * ways.len() as f32) as usize % ways.len()] = true;
            }
        }
        let round = ways.iter().filter(|way| **way).count();
        assert!(round >= COLUMNS * 2 - 6, "{kind:?}: {ways:?}");
    }
}

#[test]
fn nobody_else_has_one() {
    for kind in [
        CreatureKind::Human,
        CreatureKind::Horse,
        CreatureKind::Giant,
    ] {
        assert!(taur_join(&Layout::of(kind).unwrap()).is_empty());
    }
}
