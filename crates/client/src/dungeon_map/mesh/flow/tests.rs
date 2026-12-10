use super::*;

#[test]
fn speeds_by_drop() {
    assert_eq!(speed_at(0.0), 0.0, "level water is still");
    assert_eq!(speed_at(STILL_BELOW), 0.0);
    assert_eq!(speed_at(1.0), SLOWEST_FLOW);
    assert_eq!(speed_at(2.0), SLOWEST_FLOW * 2.0);
    assert_eq!(speed_at(4.0), SLOWEST_FLOW * 4.0);
    assert_eq!(speed_at(40.0), SLOWEST_FLOW * 4.0, "no faster");
}

/// No jumps: a little more drop is a little more speed, so neighbouring
/// vertices on slightly different slopes move alike.
#[test]
fn speed_changes_smoothly() {
    let mut drop = 0.0;
    while drop < 6.0 {
        let step = (speed_at(drop + 0.01) - speed_at(drop)).abs();
        assert!(step <= SLOWEST_FLOW * 0.03, "at {drop}: {step}");
        drop += 0.01;
    }
}

#[test]
fn flows_downhill() {
    let per_16th = CELL_SIZE * DRAWN_PER_16TH;
    // Dropping two 16ths a cell towards the east.
    let east = |at: Vec3| -at.x / CELL_SIZE * 2.0 * per_16th;
    let flow = flow_at(Vec3::new(30.0, 0.0, 70.0), east);
    assert!(
        (flow - Vec2::X * SLOWEST_FLOW * 2.0).length() < 1e-4,
        "{flow}"
    );
    // Rising towards the south: it flows north.
    let south = |at: Vec3| at.z / CELL_SIZE * per_16th;
    let flow = flow_at(Vec3::ZERO, south);
    assert!(
        (flow - Vec2::NEG_Y * SLOWEST_FLOW).length() < 1e-4,
        "{flow}"
    );
    assert_eq!(flow_at(Vec3::ONE, |_| 3.0), Vec2::ZERO, "level");
}
