use super::*;
use crate::bonus::{Bonus, Stat as BonusStat, item_bonuses};
use crate::crafting_bench::{BenchTools, Craft};
use crate::herb::Stat;
use crate::id::Id;
use crate::item::{Item, ItemKind};
use crate::potion::{Contents, Dose};
use crate::sheet::Attribute;
use crate::vitals::Vital;

fn potion(doses: &[(Stat, i16)]) -> Contents {
    Contents::new(doses.iter().map(|&(stat, step)| Dose { stat, step }))
}

#[test]
fn a_potion_leaves_its_strongest_lasting_effect() {
    let contents = potion(&[
        (Stat::Strength, 2),
        (Stat::Darkvision, 9),
        (Stat::Agility, -3),
    ]);
    let quenched = Quenched::of(&contents).unwrap();
    assert_eq!((quenched.stat, quenched.step), (Stat::Agility, -3));
    let agility = Bonus::flat(BonusStat::Attribute(Attribute::Agility), -300);
    assert_eq!(quenched.bonus(), Some(agility));
    assert_eq!(Quenched::of(&potion(&[(Stat::Darkvision, 4)])), None);
}

#[test]
fn quenching_in_a_potion_makes_it_magic() {
    let mut sword = Item::new(Id::for_test(1), ItemKind::Longsword);
    Quench::Water.apply(&mut sword);
    assert!(sword.quenched.is_none() && !sword.made.magical);
    Quench::Potion(potion(&[(Stat::Health, 4)])).apply(&mut sword);
    assert!(sword.made.magical);
    let most = Bonus::flat(BonusStat::Most(Vital::Health), 2000);
    assert!(item_bonuses(&sword).contains(&most));
}

#[test]
fn heat_needs_a_lit_fired_bench() {
    assert_eq!(heat_at(None, 0), Heat::Cold);
    let mut hearth = BenchTools::new(Craft::Hearth);
    assert_eq!(heat_at(Some(&hearth), 0), Heat::Cold);
    hearth.always_lit = true;
    assert_eq!(heat_at(Some(&hearth), 0), Heat::Lit);
    let mut alchemy = BenchTools::new(Craft::Alchemy);
    alchemy.always_lit = true;
    assert_eq!(heat_at(Some(&alchemy), 0), Heat::Cold);
}
