use super::*;
use crate::hall::RUNES;
use crate::inn::spots;

fn knowing(runes: &[u8]) -> KnownRunes {
    let mut known = KnownRunes::default();
    runes.iter().for_each(|&rune| known.learn(rune));
    known
}

#[test]
fn the_hands_go_round_all_eight_gates_of_the_planet() {
    let first = GatePlace::from_number(1_234_567);
    let mut seen = BTreeSet::new();
    let mut gate = first;
    for _ in 0..WORLD_GATES {
        assert_eq!(gate.address().seed(), first.address().seed());
        assert_eq!(turned(turned(gate, true), false), gate);
        seen.insert(gate.address().entrance());
        gate = turned(gate, true);
    }
    assert_eq!(gate, first);
    assert_eq!(seen.len(), WORLD_GATES);
}

#[test]
fn planets_are_visited_once_however_many_of_their_gates_were() {
    let gate = GatePlace::from_number(99);
    let seed = gate.address().seed();
    let gates = [gate.number(), turned(gate, true).number()];
    assert_eq!(visited_planets(gates), BTreeSet::from([seed]));
    let shown = planet_gate(seed).expect("one of the Hall's");
    assert_eq!(shown.address().seed(), seed);
    assert_eq!(planet_gate(u32::MAX), None);
}

#[test]
fn a_rune_changes_only_between_two_known_ones() {
    let code = GatePlace::from_number(42).code();
    let from = code.0[2];
    let to = (from + 1) % RUNES.len() as u8;
    let ask = (2, from, to);
    assert_eq!(changed(code, knowing(&[from]), ask), None);
    assert_eq!(changed(code, knowing(&[to]), ask), None);
    let both = knowing(&[from, to]);
    let new = changed(code, both, ask).expect("both known");
    assert_eq!(new.0[2], to);
    assert_eq!(changed(new, both, (2, to, from)), Some(code));
    // Asked of an address since changed, or of no rune of it.
    assert_eq!(changed(new, both, ask), None);
    assert_eq!(changed(code, both, (7, from, to)), None);
    assert_eq!(changed(code, both, (2, from, 32)), None);
}

#[test]
fn an_address_leads_to_its_gate_or_nowhere() {
    let gate = GatePlace::from_number(7);
    assert_eq!(dialled(gate.code()), Dialled::Gate(gate));
    let mut code = gate.code();
    let nowhere = (0..32).any(|rune| {
        code.0[0] = rune;
        dialled(code) == Dialled::Nowhere
    });
    assert!(nowhere);
}

#[test]
fn it_is_reached_from_beside_it_and_the_door_but_not_through_walls() {
    let at = |cell| in_reach(inn::GROUND, Spot::middle_of(cell));
    assert!(at(spots::ARRIVAL));
    assert!(at(spots::ENTRANCE));
    assert!(!at(spots::START));
    let east = spots::FOYER_EAST.x + 2;
    assert!(!at((east, spots::FOYER_EAST.y)));
    assert!(!in_reach(inn::UPSTAIRS, Spot::middle_of(spots::ARRIVAL)));
}
