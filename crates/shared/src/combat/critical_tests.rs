use super::*;
use crate::rng::Seed;
use crate::vitals::Points;

#[test]
fn a_blow_on_someone_unaware_is_always_a_critical() {
    assert_eq!(Critical::of_blow(true), Some(Critical::Unaware));
    assert_eq!(Critical::of_blow(false), None);
}

#[test]
fn a_critical_doubles_the_harm() {
    let harm = Points(12_345);
    assert_eq!(critical_harm(harm, Some(Critical::Unaware)), Points(24_690));
    assert_eq!(critical_harm(harm, None), harm);
    assert_eq!(
        critical_harm(Points(u32::MAX), Some(Critical::Unaware)),
        Points(u32::MAX)
    );
}

#[test]
fn skill_criticals_grow_with_skill_to_about_a_tenth() {
    assert_eq!(skill_chance(0, 0), 0);
    assert_eq!(skill_chance(SKILL_CRITICAL_FROM, 0), 0);
    assert_eq!(skill_chance(100, 0), SKILL_CRITICAL_MOST);
    assert_eq!(skill_chance(100, 100), SKILL_CRITICAL_MOST / 2);
    let mut last = 0;
    for skill in 0..=100 {
        let chance = skill_chance(skill, 30);
        assert!(chance >= last, "{skill}% gave {chance}, less than {last}");
        last = chance;
    }
    // Defence only ever lowers it.
    assert!(skill_chance(60, 80) < skill_chance(60, 0));
}

#[test]
fn skill_criticals_roll_about_as_often_as_their_chance() {
    let rolls = |attack, defence| {
        (0..20_000u64)
            .filter(|n| rolls_skill_critical(attack, defence, &Seed::new(*n).rng()))
            .count()
    };
    assert_eq!(rolls(5, 0), 0);
    let master = rolls(100, 0);
    assert!((1_700..2_300).contains(&master), "{master} of 20000");
    let equals = rolls(100, 100);
    assert!((800..1_200).contains(&equals), "{equals} of 20000");
}

#[test]
fn a_skill_roll_leaves_the_blows_luck_as_it_was() {
    let rng = Seed::new(7).rng();
    let mut before = rng.clone();
    let _ = rolls_skill_critical(100, 0, &rng);
    let mut after = rng.clone();
    assert_eq!(before.next_u64(), after.next_u64());
    // The same blow always rolls the same.
    let again = rolls_skill_critical(100, 0, &rng);
    assert_eq!(rolls_skill_critical(100, 0, &rng), again);
}

#[test]
fn a_skilled_blow_is_a_critical() {
    assert_eq!(Critical::of_skill(true), Some(Critical::Skill));
    assert_eq!(Critical::of_skill(false), None);
}
