use shared::behaviour::Caste;
use shared::creature::CreatureKind;

use super::*;

const ALL: [CreatureKind; 5] = [
    CreatureKind::GiantAnt,
    CreatureKind::GiantBeetle,
    CreatureKind::GiantCentipede,
    CreatureKind::GiantScorpion,
    CreatureKind::GiantSpider,
];

fn layouts() -> Vec<Layout> {
    let castes = Caste::ALL.map(|caste| Layout::of_caste(CreatureKind::GiantAnt, caste));
    let taurs = [CreatureKind::Drider, CreatureKind::ScorpionMan].map(Layout::of);
    (ALL.map(Layout::of).into_iter())
        .chain(castes)
        .chain(taurs)
        .flatten()
        .collect()
}

#[test]
fn each_is_drawn_as_what_it_is() {
    let kinds = ALL.map(|kind| Kind::of(&Layout::of(kind).expect("a body")));
    let wanted = [
        Kind::Ant,
        Kind::Beetle,
        Kind::Centipede,
        Kind::Scorpion,
        Kind::Spider,
    ];
    assert_eq!(kinds, wanted);
    let taur = |kind| Kind::of(&Layout::of(kind).expect("a body"));
    assert_eq!(taur(CreatureKind::Drider), Kind::Spider);
    assert_eq!(taur(CreatureKind::ScorpionMan), Kind::Scorpion);
}

#[test]
fn every_plate_faces_outwards() {
    // Its faces' own ways out agree with the smooth ones laid on them.
    for layout in layouts() {
        let shell = build(&layout);
        assert_eq!(shell.triangles.len(), shell.normals.len());
        let wrong = (shell.triangles.iter().zip(&shell.normals))
            .filter(|([a, b, c], normals)| {
                let out = (*b - *a).cross(*c - *a);
                let smooth: Vec3 = normals.iter().sum();
                out.length() > 1.0 && out.normalize().dot(smooth.normalize_or_zero()) < 0.0
            })
            .count();
        let share = wrong as f32 / shell.triangles.len() as f32;
        assert!(share < 0.01, "{:?}: {wrong} inside out", Kind::of(&layout));
    }
}

#[test]
fn nothing_is_under_the_ground_and_both_sides_are_alike() {
    for layout in layouts() {
        let shell = build(&layout);
        let (mut low, mut left, mut right) = (f32::MAX, 0.0_f32, 0.0_f32);
        for at in shell.corners() {
            assert!(at.is_finite());
            low = low.min(at.y);
            (left, right) = (left.max(at.x), right.max(-at.x));
        }
        assert!(low > -6.0, "{:?}: {low}", Kind::of(&layout));
        assert!((left - right).abs() < 0.5, "{left} {right}");
    }
}

#[test]
fn its_back_is_as_high_as_it_lies_on() {
    for layout in layouts().iter().filter(|layout| layout.upper.is_none()) {
        let highest = |faces: &[super::super::Triangle]| {
            (faces.iter().flatten()).fold(f32::MIN, |most, at| most.max(at.y))
        };
        let (back, told) = (
            highest(&trunk(layout)),
            back_height(layout).expect("a back"),
        );
        assert!(
            (back - told).abs() < 0.06 * told,
            "{:?}: {back} {told}",
            Kind::of(layout)
        );
    }
    let drider = Layout::of(CreatureKind::Drider).expect("a body");
    assert_eq!(back_height(&drider), None);
}

#[test]
fn it_has_no_more_than_a_crowd_can_bear() {
    for layout in layouts() {
        let made = made(&layout);
        let painted: usize = (made.painted.iter())
            .map(|(piece, _)| piece.triangles.len())
            .sum();
        let all = made.trunk.triangles.len() + made.limbs.triangles.len() + painted;
        assert!(all < 6000, "{:?}: {all}", Kind::of(&layout));
    }
}
