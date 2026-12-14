use super::*;
use crate::mob::natives::natives;

/// The rosters of many planets.
fn planets() -> Vec<Roster> {
    (0..2000)
        .map(|n| Roster::of_planet(Seed::new(n).derive("pois")))
        .collect()
}

#[test]
fn every_planet_has_enough_kinds_and_most_well_over() {
    let mut counts: Vec<usize> = planets().into_iter().map(Roster::count).collect();
    counts.sort_unstable();
    assert!(counts[0] >= Roster::fewest(), "{}", counts[0]);
    let median = counts[counts.len() / 2];
    let all = CreatureKind::ALL.len();
    assert!(median >= Roster::fewest() + 4, "median {median}");
    assert!(median < all, "median {median} of {all}");
}

#[test]
fn every_listed_kind_lives_on_some_planets_and_not_others() {
    let planets = planets();
    for kind in CreatureKind::ALL {
        let on = planets.iter().filter(|roster| roster.has(kind)).count();
        match Roster::bits_of(kind) {
            Some(_) => assert!(
                planets.len() / 5 < on && on < planets.len(),
                "{kind:?} on {on}"
            ),
            None => assert_eq!(on, planets.len(), "{kind:?}"),
        }
    }
}

#[test]
fn kept_animals_and_people_live_everywhere() {
    use CreatureKind::{Beggar, Dwarf, Elf, Halfling, Human};
    for kind in CreatureKind::ALL {
        let kept = crate::livestock::Livestock::built_in()
            .by_kind(kind)
            .is_some();
        if kept || matches!(kind, Beggar | Dwarf | Elf | Halfling | Human) {
            assert!(Roster::bits_of(kind).is_none(), "{kind:?}");
        }
    }
}

#[test]
fn every_monster_and_native_has_bits() {
    // Natives in a placed band are people (bandits), who live everywhere.
    for native in natives().iter().filter(|native| native.band.is_none()) {
        assert!(Roster::bits_of(native.kind).is_some(), "{:?}", native.kind);
    }
    for kind in [
        CreatureKind::Kobold,
        CreatureKind::Drider,
        CreatureKind::Minotaur,
        CreatureKind::GiantAnt,
    ] {
        assert!(Roster::bits_of(kind).is_some(), "{kind:?}");
    }
}

#[test]
fn kinds_sharing_bits_turn_up_together_more_than_chance() {
    let planets = planets();
    let (one, two) = (CreatureKind::Goblin, CreatureKind::Orc);
    let n = planets.len() as u64;
    let both = planets.iter().filter(|r| r.has(one) && r.has(two)).count() as u64;
    let ones = planets.iter().filter(|r| r.has(one)).count() as u64;
    let twos = planets.iter().filter(|r| r.has(two)).count() as u64;
    // Together more often than if they were apart: both / n > (ones / n) (twos / n).
    assert!(
        both * n > ones * twos * 11 / 10,
        "{both} {ones} {twos} of {n}"
    );
    // Kinds sharing nothing are about as likely together as apart.
    let (three, four) = (CreatureKind::Drider, CreatureKind::Centaur);
    let both = planets
        .iter()
        .filter(|r| r.has(three) && r.has(four))
        .count() as u64;
    let threes = planets.iter().filter(|r| r.has(three)).count() as u64;
    let fours = planets.iter().filter(|r| r.has(four)).count() as u64;
    assert!(
        both * n < threes * fours * 11 / 10,
        "{both} {threes} {fours}"
    );
}

#[test]
fn the_same_planet_has_the_same_roster() {
    let seed = Seed::new(77).derive("pois");
    assert_eq!(Roster::of_planet(seed), Roster::of_planet(seed));
    let differ = (0..20)
        .map(|n| Roster::of_planet(Seed::new(n)).0)
        .collect::<std::collections::BTreeSet<_>>();
    assert!(differ.len() > 10);
}

#[test]
fn filtering_keeps_everything_when_nothing_would_be_left() {
    let choices = [(CreatureKind::Drider, 1), (CreatureKind::Minotaur, 2)];
    assert_eq!(Roster(0).filter(&choices), choices.to_vec());
    assert_eq!(Roster::EVERY.filter(&choices), choices.to_vec());
}
