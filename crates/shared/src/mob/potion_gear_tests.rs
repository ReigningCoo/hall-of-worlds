use super::super::PURPOSE;
use super::*;
use crate::id::Id;

#[test]
fn peoples_sometimes_carry_a_potion_or_two_and_animals_none() {
    let mut carrying = 0;
    for seed in 0..400 {
        let roll = |what: i64| Seed::new(seed).at(&[PURPOSE, what]);
        let potions = roll_potion_gear(&roll, CreatureKind::Goblin);
        assert!(potions.len() <= MOST_POTIONS as usize);
        assert!(
            potions
                .iter()
                .all(|&(kind, q)| kind == ItemKind::Bottle && q.is_some())
        );
        carrying += u32::from(!potions.is_empty());
        assert!(roll_potion_gear(&roll, CreatureKind::Wolf).is_empty());
    }
    // A quarter of 400, give or take.
    assert!((60..140).contains(&carrying), "{carrying}");
}

#[test]
fn potions_come_last_in_a_mobs_gear() {
    for seed in 0..200 {
        let roll = |what: i64| Seed::new(seed).at(&[PURPOSE, what]);
        let gear = super::super::gear::roll_gear(&roll, CreatureKind::Orc);
        let first = gear.iter().position(|(kind, _)| *kind == ItemKind::Bottle);
        if let Some(first) = first {
            assert!(
                gear[first..]
                    .iter()
                    .all(|(kind, _)| *kind == ItemKind::Bottle)
            );
        }
    }
}

#[test]
fn a_mobs_potion_is_mostly_health_sometimes_mana() {
    let (mut health, mut mana) = (0, 0);
    for n in 1..300 {
        let mut item = Item::new(Id::stand_in(n), ItemKind::Bottle);
        assert!(give_mob_potion(&mut item));
        assert!(item.is_potion());
        let doses = item.bottle().unwrap().contents().doses().to_vec();
        assert_eq!(doses.len(), 1);
        assert!((4..=8).contains(&doses[0].step));
        match doses[0].stat {
            Stat::Health => health += 1,
            Stat::Mana => mana += 1,
            other => panic!("{other:?}"),
        }
    }
    assert!(health > mana * 2 && mana > 20, "{health} {mana}");
    let mut sword = Item::new(Id::stand_in(1), ItemKind::Sword);
    assert!(!give_mob_potion(&mut sword));
}
