use shared::creature::CreatureKind::MuteSwan;

use super::*;
use crate::item_art::rig_for_tests;

fn on(on_water: bool, busking: bool) -> Swan {
    Swan {
        on_water,
        busking,
        striking: 0.0,
        seconds: 10.0,
        now: 0.0,
    }
}

#[test]
fn on_the_water_it_sits_in_it_and_stands_up_again_on_land() {
    let rig = rig_for_tests(MuteSwan);
    let mut walker = Walker::new(0.0);
    let mut pose = Pose::rest(rig.joints.len());
    swan(&mut pose, &rig, &mut walker, on(true, false));
    let spine = rig.joints[0].from.y + pose.lift.y;
    let water = -SURFACE_DROP / MODEL_SCALE;
    assert!((spine - water - AFLOAT).abs() < 1.0, "{spine} over {water}");
    let mut pose = Pose::rest(rig.joints.len());
    swan(&mut pose, &rig, &mut walker, on(false, false));
    assert_eq!(pose, Pose::rest(rig.joints.len()));
}

#[test]
fn it_pecks_first_and_then_beats_its_wings() {
    let blow = |nth| Acting {
        ability: Ability::Attack,
        started: 0.0,
        lands: 0.5,
        ready: 1.0,
        nth,
        chained: false,
    };
    assert_eq!(wing_beating(Some(&blow(0)), None, 0.5), 0.0);
    assert!(wing_beating(Some(&blow(1)), None, 0.5) > 0.9);
    assert_eq!(wing_beating(Some(&blow(1)), None, 5.0), 0.0);
    assert_eq!(wing_beating(None, None, 0.5), 0.0);
}
