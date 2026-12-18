use shared::behaviour::{Behaviours, Caste, Family};
use shared::creature::CreatureKind;
use shared::grimoire::Grimoire;
use shared::id::Id;
use shared::sheet::Feeling;
use shared::vitals::Points;

use super::super::Spot;
use super::super::choice::{Choice, Scored, choose};
use super::super::cornered::tests::open_floor;
use super::super::tests::{beside_a_mob, the_mob};
use super::super::think::{Intention, Wake};
use super::brains::{BrainFile, read};
use super::inputs::{INPUTS, Inputs, Reading};
use super::net::HIDDEN;
use super::outputs::{NOISE, OUTPUTS, slot};
use super::personality::{FULL, ORDINARY_CUNNING};
use super::*;
use crate::CharacterId;

/// A net whose first hidden unit copies input `from` and whose output for
/// `intention` is that unit, every other output scoring its bias `rest`.
fn copying(from: usize, intention: Intention, rest: i32) -> Net {
    let mut net = Net::zero();
    net.hidden[from] = 1000;
    net.out[slot(intention) * HIDDEN] = 1000;
    net.out_bias = vec![rest; OUTPUTS];
    net.out_bias[slot(intention)] = 0;
    net
}

fn inputs(set: &[(usize, i16)]) -> Inputs {
    let mut values = [0; INPUTS];
    for &(at, value) in set {
        values[at] = value;
    }
    Inputs(values)
}

#[test]
fn the_net_adds_in_whole_numbers_and_cuts_hidden_units_below_nothing() {
    let enemies = NAMES.iter().position(|&name| name == "enemies").unwrap();
    let net = copying(enemies, Intention::Retreat, -5);
    let scores = net.run(&inputs(&[(enemies, 600)]));
    assert_eq!(scores[slot(Intention::Retreat)], 600);
    assert_eq!(scores[slot(Intention::Charge)], -5);
    // A unit summing below 0 gives nothing.
    let mut net = net;
    net.hidden[enemies] = -1000;
    assert_eq!(
        net.run(&inputs(&[(enemies, 600)]))[slot(Intention::Retreat)],
        0
    );
}

#[test]
fn every_intention_has_an_output_and_every_input_a_name() {
    for (index, &intention) in SLOTS.iter().enumerate() {
        assert_eq!(slot(intention), index);
    }
    assert_eq!(slot(Intention::Cast(shared::grimoire::Role::HealSelf)), 9);
    let mut names = NAMES.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), INPUTS);
}

#[test]
fn weights_files_are_read_only_when_they_fit() {
    for text in [
        include_str!("data/prey.ron"),
        include_str!("data/predator.ron"),
        include_str!("data/warband.ron"),
        include_str!("data/caster.ron"),
        include_str!("data/hive.ron"),
    ] {
        assert!(ron::from_str::<BrainFile>(text).is_ok());
    }
    let fits = BrainFile {
        net: Some(Net::zero()),
    };
    let text = ron::to_string(&fits).unwrap();
    assert_eq!(read("test", &text), Some(Net::zero()));
    let mut short = Net::zero();
    short.hidden.pop();
    let text = ron::to_string(&BrainFile { net: Some(short) }).unwrap();
    assert_eq!(read("test", &text), None);
    assert_eq!(read("test", "(net: oops)"), None);
    assert_eq!(read("test", "(net: None)"), None);
}

#[test]
fn a_brain_moves_hand_written_scores_with_a_little_noise_less_for_the_cunning() {
    let mut scores = [0; OUTPUTS];
    scores[slot(Intention::Charge)] = 1000;
    scores[slot(Intention::Retreat)] = -400;
    let cast = Choice::Cast {
        spell: 0,
        at: Id::for_test(2),
    };
    let options = vec![
        Scored {
            choice: Choice::Attack(Id::for_test(2)),
            score: 60,
        },
        Scored {
            choice: Choice::Flee(Id::for_test(2)),
            score: 30,
        },
        Scored {
            choice: cast,
            score: 77,
        },
    ];
    for thoughts in 0..50 {
        let dull = Judged {
            scores,
            roll: (Id::for_test(1), thoughts),
            cunning: 0,
        };
        let mut moved = options.clone();
        dull.adjust(&mut moved);
        // At most `ADJUST_MOST` either way.
        assert!((110 - NOISE..=110 + NOISE).contains(&moved[0].score));
        assert!((10 - NOISE..=10 + NOISE).contains(&moved[1].score));
        // Casts are chosen in their turns, by the hand-written scores still.
        assert_eq!(moved[2].score, 77);
        let mut again = options.clone();
        dull.adjust(&mut again);
        assert_eq!(again, moved);
    }
    let sharp = Judged {
        scores,
        roll: (Id::for_test(1), 3),
        cunning: FULL,
    };
    let mut moved = options;
    sharp.adjust(&mut moved);
    assert_eq!((moved[0].score, moved[1].score), (110, 10));
}

#[test]
fn personality_and_cunning_come_from_the_id() {
    let one = Personality::of(Id::for_test(1));
    assert_eq!(one, Personality::of(Id::for_test(1)));
    let differ = (2..20).any(|n| Personality::of(Id::for_test(n)) != one);
    assert!(differ);
    for n in 0..200 {
        let id = Id::for_test(n);
        assert!(
            Personality::of(id)
                .named()
                .iter()
                .all(|&(_, v)| (0..=FULL).contains(&v))
        );
        assert!((0..=ORDINARY_CUNNING).contains(&cunning(id)));
    }
}

#[test]
fn a_mob_is_told_its_traits_health_personality_and_hive() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let mut mob = the_mob(&test);
    let def = Behaviours::built_in_ref().of(mob.kind);
    let at = |name: &str| NAMES.iter().position(|&one| one == name).unwrap();
    let reading = Reading {
        def,
        facts: Facts::default(),
        hive: None,
        caster: false,
        tick: 0,
    };
    let told = Inputs::of(&mob, &reading);
    assert_eq!(told.0[at("bias")], 1000);
    assert_eq!(told.0[at("health")], 1000);
    assert_eq!(
        told.0[at("aggression")],
        i16::from(def.drives.aggression.min(100)) * 10
    );
    assert_eq!(told.0[at("boldness")], Personality::of(mob.id).boldness);
    assert_eq!(told.0[at("in a hive")], 0);
    mob.hive = Some(HiveMember {
        family: Family(7),
        caste: Caste::Soldier,
        breed: 0,
        sting: false,
    });
    let record = hive_of(&[mob.clone()]);
    let reading = Reading {
        hive: Some(&record),
        ..reading
    };
    let told = Inputs::of(&mob, &reading);
    assert_eq!(told.0[at("in a hive")], 1000);
    assert_eq!(told.0[at("soldier")], 1000);
    assert_eq!(told.0[at("hive near")], 100);
    assert_eq!(told.0[at("queen lives")], 0);
}

/// The hive think on an open floor, with nobody else about.
fn hive_think(mobs: &mut [super::super::Mob], hives: &mut Hives, tick: u64) {
    let level = open_floor();
    let mut due = std::collections::BTreeSet::new();
    think_hives(
        mobs,
        hives,
        &mut due,
        (&level, &[], Behaviours::built_in_ref(), &Brains::default()),
        tick,
    );
}

fn hive_of(mobs: &[super::super::Mob]) -> super::hive::HiveRecord {
    let mut hives = Hives::default();
    hive_think(&mut mobs.to_vec(), &mut hives, 0);
    hives.0.into_values().next().unwrap()
}

#[test]
fn a_hive_thinks_once_for_all_and_its_alarm_recruits_those_near() {
    let test = beside_a_mob(CreatureKind::Wolf, 4);
    let one = the_mob(&test);
    let member = |n: u128, at: (i64, i64), caste: Caste| {
        let mut mob = one.clone();
        mob.id = Id::for_test(n);
        mob.put(at);
        mob.hive = Some(HiveMember {
            family: Family(1),
            caste,
            breed: 0,
            sting: false,
        });
        mob
    };
    let mut mobs = vec![
        member(1, (0, 0), Caste::Queen),
        member(2, (3, 0), Caste::Worker),
        member(3, (40, 0), Caste::Scout),
        one.clone(),
    ];
    let mut hives = Hives::default();
    hive_think(&mut mobs, &mut hives, 10);
    let record = &hives.0[&Family(1)];
    assert_eq!(record.members.len(), 3);
    assert!(record.queen && record.alarm.is_none());
    assert_eq!(record.near((0, 0)), 2);
    // The worker is harmed: an alarm is laid, the queen near is woken, the
    // scout far off is not.
    mobs[1].think.wake(Wake::Harmed);
    hive_think(&mut mobs, &mut hives, 11);
    assert_eq!(hives.0[&Family(1)].alarm, Some(((3, 0), 11)));
    assert_eq!(mobs[0].think.woken(), Some(Wake::Alarm));
    assert_eq!(mobs[2].think.woken(), None);
    assert_eq!(mobs[3].think.woken(), None);
    // The scent fades once nobody lays it again.
    mobs[0] = member(1, (0, 0), Caste::Queen);
    mobs[1] = member(2, (3, 0), Caste::Worker);
    hive_think(&mut mobs, &mut hives, 11 + super::hive::ALARM_TICKS);
    assert_eq!(hives.0[&Family(1)].alarm, None);
}

#[test]
fn a_trained_brain_tips_the_hand_written_scores() {
    let test = beside_a_mob(CreatureKind::Goblin, 4);
    let mut mob = the_mob(&test);
    mob.put((0, 0));
    mob.heading = shared::facing::Heading::WEST;
    let character = CharacterId(Id::for_test(9));
    (mob.memory).remember_harm(character, Points::whole(1), Feeling::Neutral);
    let enemy = Spot {
        id: Id::for_test(9),
        character: Some(character),
        kind: CreatureKind::Human,
        position: (-3, 0),
        at: shared::spot::Spot::middle_of((-3, 0)),
        scent: 100,
        member: None,
        flight: None,
        sneaking: false,
    };
    let level = open_floor();
    let rules = (Behaviours::built_in_ref(), Grimoire::built_in_ref());
    let chosen = |brain: Option<&Judged>| {
        let rules = (rules.0, rules.1, brain);
        let seen = std::slice::from_ref(&enemy);
        choose(&mob, &level, seen, (&[], &[], &[]), rules, 0)
            .1
            .chosen
    };
    let leaning = |intention: Intention| {
        let mut scores = [-1000; OUTPUTS];
        scores[slot(intention)] = 1000;
        Judged {
            scores,
            roll: (mob.id, 0),
            cunning: FULL,
        }
    };
    let id = enemy.id;
    assert_eq!(
        chosen(Some(&leaning(Intention::Charge))),
        Some(Choice::Attack(id))
    );
    assert_eq!(
        chosen(Some(&leaning(Intention::Retreat))),
        Some(Choice::Flee(id))
    );
    // However it leans, an angry goblin still fights: the rules stay the base.
    let against = Judged {
        scores: [-1000; OUTPUTS],
        roll: (mob.id, 0),
        cunning: FULL,
    };
    assert_eq!(chosen(Some(&against)), Some(Choice::Attack(id)));
}

#[test]
fn a_brain_rules_out_what_it_moves_below_nothing() {
    let mut scores = [0; OUTPUTS];
    scores[slot(Intention::Retreat)] = -1000;
    let cast = Choice::Cast {
        spell: 0,
        at: Id::for_test(2),
    };
    let mut options = vec![
        Scored {
            choice: Choice::Attack(Id::for_test(2)),
            score: 0,
        },
        Scored {
            choice: Choice::Flee(Id::for_test(2)),
            score: 40,
        },
        Scored {
            choice: cast,
            score: 77,
        },
    ];
    let judged = Judged {
        scores,
        roll: (Id::for_test(1), 0),
        cunning: FULL,
    };
    judged.adjust(&mut options);
    let left: Vec<Choice> = options.iter().map(|option| option.choice).collect();
    assert_eq!(left, [Choice::Attack(Id::for_test(2)), cast]);
}

#[test]
fn only_the_hive_and_colony_nets_beat_the_hand_written_scores() {
    // PR 11's nets came out even with the hand-written scores on fresh seeds,
    // so those categories keep them; PR 14's hive and colony nets beat theirs.
    let brains = Brains::built_in();
    for net in [
        &brains.prey,
        &brains.predator,
        &brains.warband,
        &brains.caster,
    ] {
        assert!(net.is_none());
    }
    assert!(brains.hive.is_some());
    assert!(brains.colony.is_some());
}
