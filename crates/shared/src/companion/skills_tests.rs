use super::Job;
use super::skills::{CRAFTS, job_skills, roll_skills, take_in};
use crate::creature::CreatureKind;
use crate::item::Quality;
use crate::rng::Seed;
use crate::skill::{SkillId, Skills, practice_for};

fn id(path: &str) -> SkillId {
    SkillId::find(path).unwrap_or_else(|| panic!("no skill {path}"))
}

#[test]
fn every_path_is_in_the_tree() {
    for job in Job::ALL {
        for (path, _) in job_skills(job) {
            id(path);
        }
    }
    for craft in CRAFTS {
        assert!(
            !id(craft).children().is_empty(),
            "{craft} has no sub-skills"
        );
    }
}

#[test]
fn the_same_seed_rolls_the_same_sheet() {
    let roll = || {
        roll_skills(
            CreatureKind::Human,
            Some(Job::Archer),
            Quality::Common,
            Seed::new(7),
        )
    };
    assert_eq!(roll(), roll());
    let other = roll_skills(
        CreatureKind::Human,
        Some(Job::Archer),
        Quality::Common,
        Seed::new(8),
    );
    assert_ne!(roll(), other);
}

#[test]
fn a_job_knows_its_own_skills() {
    for job in Job::ALL {
        let sheet = roll_skills(
            CreatureKind::Human,
            Some(job),
            Quality::Common,
            Seed::new(3),
        );
        for (path, percent) in job_skills(job) {
            let have = sheet.percent(id(path));
            assert!(
                have * 100 >= percent * 85 - 100,
                "{job:?} {path}: {have}% for {percent}%"
            );
        }
    }
    let archer = roll_skills(
        CreatureKind::Human,
        Some(Job::Archer),
        Quality::Common,
        Seed::new(3),
    );
    assert!(!archer.knows(id("magic/divine/healing")));
}

#[test]
fn quality_raises_the_sheet() {
    let bow = id("combat/ranged/bow");
    let at = |quality| {
        roll_skills(
            CreatureKind::Human,
            Some(Job::Archer),
            quality,
            Seed::new(11),
        )
        .percent(bow)
    };
    assert!(at(Quality::Poor) < at(Quality::Common));
    assert!(at(Quality::Common) < at(Quality::Legendary));
}

#[test]
fn everyone_knows_one_craft() {
    let sheet = roll_skills(CreatureKind::Dwarf, None, Quality::Common, Seed::new(5));
    let known = (CRAFTS.iter())
        .filter(|craft| id(craft).children().iter().all(|&sub| sheet.knows(sub)))
        .count();
    assert_eq!(known, 1);
}

#[test]
fn taking_in_never_lowers_and_reaches_the_other() {
    let mut sheet = Skills::default();
    let healing = id("magic/divine/healing");
    let fire = id("magic/arcane/fire");
    sheet.practise(fire, practice_for(40));
    let mut magic = Skills::default();
    magic.practise(healing, practice_for(20));
    magic.practise(fire, practice_for(10));
    take_in(&mut sheet, &magic);
    assert!(sheet.practice(healing) >= magic.practice(healing));
    assert_eq!(sheet.percent(fire), 40);
    for (node, practice) in magic.known() {
        assert!(sheet.practice(node) >= practice);
    }
}

#[test]
fn a_thinker_by_skills() {
    use crate::companion::Kit;
    let mut skills = Skills::default();
    skills.practise(id("magic/arcane/fire"), practice_for(30));
    assert!(Kit::default().with_skills(&skills).thinker);
    skills.practise(id("combat/melee/axe"), practice_for(60));
    assert!(!Kit::default().with_skills(&skills).thinker);
}
