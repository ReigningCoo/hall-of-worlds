use super::recovery::recovery;
use super::*;
use crate::hall::GateAddress;
use crate::rng::Seed;

const ENTRANCES: std::ops::Range<u8> = 0..8;

/// Many servers, each with many planets, spread over the whole Hall.
fn servers_and_planets() -> impl Iterator<Item = (DarkGates, u32)> {
    (0..40).flat_map(|server| {
        let gates = DarkGates::new(Seed::new(server));
        (0..500).map(move |n| (gates, n * 1_073_741 % crate::hall::PLANETS))
    })
}

fn gate(planet: u32, entrance: u8) -> GateAddress {
    GateAddress::new(planet, entrance).expect("one of the Hall's")
}

/// The one gate that is dark; fails unless exactly one is.
fn dark(gates: DarkGates, planet: u32, relit: Option<Relit>, now: u64) -> u8 {
    let dark: Vec<u8> = ENTRANCES
        .filter(|&e| gates.state(gate(planet, e), relit, now) == GateState::Dark)
        .collect();
    assert_eq!(dark.len(), 1, "planet {planet}: {dark:?}");
    dark[0]
}

#[test]
fn every_planet_starts_with_exactly_one_dark_gate_and_any_may_be_it() {
    let mut counts = [0u32; 8];
    for (gates, planet) in servers_and_planets() {
        let first = dark(gates, planet, None, 0);
        assert_eq!(first, dark(gates, planet, None, u64::MAX));
        counts[usize::from(first)] += 1;
    }
    // 20,000 planets over 8 gates: 2,500 each, give or take.
    assert!(
        counts.iter().all(|n| (2250..2750).contains(n)),
        "{counts:?}"
    );
}

#[test]
fn servers_have_different_dark_gates() {
    let [a, b] = [1, 2].map(|server| DarkGates::new(Seed::new(server)));
    let same = (0..1000)
        .filter(|&planet| a.on_planet(planet, None, 0) == b.on_planet(planet, None, 0))
        .count();
    assert!((75..175).contains(&same), "{same} of 1000 alike");
}

#[test]
fn which_gates_are_dark_never_changes_between_versions() {
    let gates = DarkGates::new(Seed::new(12345));
    let first: Vec<u8> = (0..8).map(|planet| dark(gates, planet, None, 0)).collect();
    assert_eq!(first, GOLDEN_FIRST);
}

const GOLDEN_FIRST: [u8; 8] = [1, 1, 1, 3, 3, 1, 7, 0];

#[test]
fn another_gate_goes_dark_a_day_after_each_is_restored() {
    for (gates, planet) in servers_and_planets().step_by(7) {
        let mut relit = None;
        let mut now = 1_000;
        for round in 0..12 {
            let entrance = dark(gates, planet, relit, now);
            let last = relit.map(|relit: Relit| relit.entrance);
            assert_ne!(Some(entrance), last, "the one just restored");
            let kept = gates.relight(gate(planet, entrance), relit, now).unwrap();
            assert_eq!((kept.entrance, kept.round, kept.at), (entrance, round, now));
            relit = Some(kept);

            let restored = now + RECOVERY_TICKS;
            for at in [now, now + 1, restored - 1] {
                for e in ENTRANCES {
                    let state = gates.state(gate(planet, e), relit, at);
                    let recovering = matches!(state, GateState::Recovering { .. });
                    assert_eq!(recovering, e == entrance);
                    assert_ne!(state, GateState::Dark);
                }
            }
            for at in [restored, restored + RESPITE_TICKS - 1] {
                assert_eq!(gates.on_planet(planet, relit, at), PlanetGates::AllWorking);
            }
            now = restored + RESPITE_TICKS;
        }
    }
}

#[test]
fn only_a_dark_gate_can_be_relit() {
    let gates = DarkGates::new(Seed::new(9));
    let planet = 12345;
    let first = dark(gates, planet, None, 0);
    for e in ENTRANCES.filter(|&e| e != first) {
        assert_eq!(gates.relight(gate(planet, e), None, 0), None);
    }
    let relit = gates.relight(gate(planet, first), None, 0);
    for now in [0, RECOVERY_TICKS, relit.unwrap().next_dark_at() - 1] {
        for e in ENTRANCES {
            assert_eq!(gates.relight(gate(planet, e), relit, now), None);
        }
    }
}

#[test]
fn recovery_only_rises_quickly_at_first_and_ends_at_one_moment() {
    let shares: Vec<u32> = (0..RECOVERY_TICKS).map(recovery).collect();
    assert_eq!(shares[0], 0);
    assert!(shares.is_sorted());
    // No jumps on the way, and short of whole until the hour is up.
    assert!(shares.windows(2).all(|pair| pair[1] - pair[0] <= 1));
    let last = *shares.last().unwrap();
    assert!(
        (LAST_RECOVERY - 1..=LAST_RECOVERY).contains(&last),
        "{last}"
    );
    const { assert!(LAST_RECOVERY < FULL_RECOVERY) };
    // Each quarter of the hour brings less than the one before.
    let quarter = shares.len() / 4;
    let at = [0, 1, 2, 3].map(|n| shares[n * quarter]);
    let gains = [at[1] - at[0], at[2] - at[1], at[3] - at[2], last - at[3]];
    assert!(gains.is_sorted_by(|a, b| a > b), "{gains:?}");
    assert!(at[1] > LAST_RECOVERY / 2);
}

#[test]
fn a_clock_put_back_or_at_its_end_does_no_harm() {
    let gates = DarkGates::new(Seed::new(3));
    let relit = |at| Relit {
        entrance: 2,
        round: u32::MAX,
        at,
    };
    let start = PlanetGates::Recovering {
        entrance: 2,
        share: 0,
    };
    assert_eq!(gates.on_planet(7, Some(relit(500)), 100), start);
    let end = gates.on_planet(7, Some(relit(u64::MAX)), u64::MAX);
    assert!(matches!(end, PlanetGates::Dark(e) if e != 2));
}
