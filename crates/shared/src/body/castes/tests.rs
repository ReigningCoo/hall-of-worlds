use super::*;
use crate::body::Role;

fn of(caste: Caste) -> Layout {
    Layout::of_caste(CreatureKind::GiantAnt, caste).unwrap()
}

#[test]
fn a_giant_ant_stands_on_six_jointed_legs_with_a_head_and_gaster() {
    let worker = Layout::of(CreatureKind::GiantAnt).unwrap();
    let legs = worker
        .limbs()
        .filter(|limb| limb.role == Role::JointedLeg)
        .count();
    assert_eq!(legs, 6);
    assert!(worker.head.length > 0);
    assert!(worker.parts.abdomen > 0 && worker.parts.mandibles > 0 && worker.parts.antennae > 0);
    assert_eq!(of(Caste::Worker), worker);
}

#[test]
fn castes_look_their_part() {
    let worker = of(Caste::Worker);
    assert!(of(Caste::Soldier).head.length > worker.head.length);
    assert!(of(Caste::Soldier).parts.mandibles > worker.parts.mandibles);
    assert!(of(Caste::Scout).parts.antennae > worker.parts.antennae);
    assert!(of(Caste::Queen).parts.abdomen > 2 * worker.parts.abdomen);
    assert!(of(Caste::Queen).spine.base[1] > worker.spine.base[1]);
}

#[test]
fn other_kinds_have_no_caste_shapes() {
    let wolf = CreatureKind::Wolf;
    assert_eq!(Layout::of_caste(wolf, Caste::Queen), Layout::of(wolf));
}
