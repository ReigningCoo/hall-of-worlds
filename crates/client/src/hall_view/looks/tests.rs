use super::*;

const PLACE: u32 = 5;

fn told(state: Option<GateState>, open: bool) -> BrokenGates {
    let gate = state.map(|state| BrokenGate {
        place: PLACE,
        state,
        open,
    });
    BrokenGates(gate.into_iter().map(|gate| (PLACE, gate)).collect())
}

fn recovering(share: u32) -> BrokenGates {
    told(Some(GateState::Recovering { share }), true)
}

/// The looks after being told `broken` at once, just come into sight.
fn come_upon(broken: &BrokenGates, won: bool) -> BrokenLooks {
    let mut looks = BrokenLooks::default();
    looks.follow(broken, won, &HashSet::new(), 100.0);
    looks
}

fn watching() -> HashSet<u32> {
    HashSet::from([PLACE])
}

#[test]
fn a_gate_just_come_into_sight_is_drawn_as_it_is() {
    let dark = come_upon(&told(Some(GateState::Dark), false), false);
    let look = dark.get(PLACE).unwrap();
    assert!(look.burn.stays_at(1.0) && look.fill.stays_at(0.0));
    let half = come_upon(&recovering(500), false);
    let look = half.get(PLACE).unwrap();
    assert!(look.burn.stays_at(0.5) && look.fill.stays_at(0.5));
}

#[test]
fn a_winners_gate_is_burnt_but_has_its_water() {
    let open = come_upon(&told(Some(GateState::Dark), true), true);
    let look = open.get(PLACE).unwrap();
    assert!(look.burn.stays_at(1.0) && look.fill.stays_at(1.0));
    let relit = come_upon(&recovering(100), true);
    assert!(relit.get(PLACE).unwrap().fill.stays_at(1.0));
}

#[test]
fn recovery_never_jumps() {
    let mut looks = come_upon(&recovering(200), false);
    looks.follow(&recovering(260), false, &watching(), 101.0);
    let look = looks.get(PLACE).unwrap();
    assert!((look.burn.at(101.0) - 0.8).abs() < 1e-6);
    assert!((look.burn.at(110.0) - 0.74).abs() < 1e-6);
}

#[test]
fn a_gate_restored_in_sight_has_its_moment_once() {
    let mut looks = come_upon(&recovering(900), false);
    looks.follow(&told(None, false), false, &watching(), 200.0);
    let look = *looks.get(PLACE).unwrap();
    assert_eq!(look.restored, Some(200.0));
    // Told of others meanwhile: it goes on.
    looks.follow(&told(None, false), false, &watching(), 202.0);
    assert_eq!(looks.get(PLACE), Some(&look));
    looks.settle(200.0 + RESTORING_SECONDS);
    assert!(looks.get(PLACE).is_none());
}

#[test]
fn a_gate_out_of_sight_is_only_forgotten() {
    let mut looks = come_upon(&recovering(900), false);
    looks.follow(&told(None, false), false, &HashSet::new(), 200.0);
    assert!(looks.get(PLACE).is_none());
}

#[test]
fn a_gate_going_dark_in_sight_burns_slowly() {
    let mut looks = BrokenLooks::default();
    let dark = told(Some(GateState::Dark), false);
    looks.follow(&dark, false, &watching(), 50.0);
    let look = looks.get(PLACE).unwrap();
    assert_eq!(look.burn.at(50.0), 0.0);
    assert_eq!(look.burn.at(54.0), 0.5);
    assert_eq!(look.burn.at(58.0), 1.0);
}
