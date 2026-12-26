use shared::body::Layout;
use shared::creature::CreatureKind;
use shared::sheet::DragonForm;

use super::*;
use crate::item_art::rig_of_layout_for_tests;

#[test]
fn a_wave_runs_back_along_it_and_its_front_keeps_its_way() {
    let form = Some(DragonForm::Wingless);
    let rig = rig_of_layout_for_tests(&Layout::in_form(CreatureKind::Dragon, form).unwrap());
    assert!(rig.winds);
    let wound = |now: f32| {
        let mut pose = Pose::rest(rig.joints.len());
        wind(&mut pose, &rig, 1.0, (now, 0.0, false));
        pose
    };
    let (first, later) = (wound(0.0), wound(0.6));
    assert_eq!(first.turns[0], Quat::IDENTITY);
    assert_ne!(first, later);
    let bent = |pose: &Pose| pose.turns.iter().filter(|turn| turn.w < 0.9999).count();
    assert!(bent(&first) > 6, "{}", bent(&first));
}
