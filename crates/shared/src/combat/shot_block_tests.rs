//! Shields stopping shots (shields plan PR 4).

use super::*;
use crate::bonus::Raised;
use crate::creature::{CreatureKind, Size};
use crate::facing::Heading;
use crate::hit_location::Sector;
use crate::id::Id;
use crate::item::Quality;
use crate::rng::Seed;
use crate::sheet::Attributes;
use crate::shield::{Family, MOST_COVER};
use crate::skill::{SkillId, Skills};
use crate::spot::Spot;

fn shield(family: Family, face_cm2: u32) -> HeldShield {
    HeldShield {
        id: Id::for_test(1),
        family,
        grams: 4000,
        quality: Quality::Common,
        size: Size::Medium,
        face_cm2,
        bash: crate::combat::Split::BLUNT,
        hardness: 100,
        working: 1000,
    }
}

fn fighter<'a>(
    attributes: &'a Attributes,
    skills: &'a Skills,
    shield: Option<HeldShield>,
) -> Fighter<'a> {
    Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes,
        skills: Some(skills),
        raised: Raised::default(),
        wielded: Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield,
            slung: None,
        },
        guard: Guard::NONE,
        worn: &[],
    }
}

fn arrow() -> Shot {
    Shot {
        harm: 5000,
        split: Split::new(0, 1000, 0),
        skill: SkillId::find("combat/ranged/bow/longbow"),
        fire: 0,
        hardness: 100,
    }
}

fn skills(path: &str, percent: u32) -> Skills {
    let mut skills = Skills::default();
    if let Some(id) = SkillId::find(path) {
        skills.set_percent(id, percent);
    }
    skills
}

#[test]
fn the_chance_follows_cover_skill_and_sight() {
    assert_eq!(block_chance(400, 1000, (0, 0), false), 400);
    assert_eq!(block_chance(400, 500, (0, 0), false), 200);
    assert_eq!(block_chance(400, 0, (0, 0), true), 0);
    // A master at a novice: halved, and never lower.
    assert_eq!(block_chance(400, 1000, (100, 0), false), 200);
    // Better than the shooter: no help.
    assert_eq!(block_chance(400, 1000, (10, 90), false), 400);
    assert_eq!(block_chance(400, 1000, (0, 0), true), 700);
    assert_eq!(block_chance(800, 1000, (0, 0), true), MOST_COVER);
}

#[test]
fn a_bigger_shield_stops_more_and_none_from_behind() {
    let attributes = Attributes::all(100);
    let none = Skills::default();
    let shooter = fighter(&attributes, &none, None);
    let small = fighter(&attributes, &none, Some(shield(Family::Buckler, 900)));
    let large = fighter(&attributes, &none, Some(shield(Family::Round, 6000)));
    let shot = arrow();
    let chance = |who: &Fighter, sector| who.shot_block_chance(&shot, &shooter, sector, false).0;
    assert!(chance(&small, Sector::Front) < chance(&large, Sector::Front));
    assert_eq!(chance(&large, Sector::Rear), 0);
    let bare = fighter(&attributes, &none, None);
    assert_eq!(chance(&bare, Sector::Front), 0);
    let seen = large
        .shot_block_chance(&shot, &shooter, Sector::Front, true)
        .0;
    assert!(seen > chance(&large, Sector::Front));
}

#[test]
fn a_skilled_shooter_gets_past_more_often() {
    let attributes = Attributes::all(100);
    let novice = Skills::default();
    let archer = skills("combat/ranged/bow/longbow", 100);
    let bearer = fighter(&attributes, &novice, Some(shield(Family::Round, 6000)));
    let shot = arrow();
    let against =
        |shooter: &Fighter| bearer.shot_block_chance(&shot, shooter, Sector::Front, false);
    let (good, poor) = (
        fighter(&attributes, &archer, None),
        fighter(&attributes, &novice, None),
    );
    assert!(against(&good) < against(&poor));
}

#[test]
fn a_blocked_shot_does_no_harm() {
    let attributes = Attributes::all(100);
    let none = Skills::default();
    let shooter = fighter(&attributes, &none, None);
    let bearer = fighter(&attributes, &none, Some(shield(Family::Tower, 12000)));
    let (from, at) = (Spot::middle_of((4, 0)), Spot::middle_of((0, 0)));
    let mut rng = Seed::new(3).rng();
    let (mut blocked, mut hit) = (0, 0);
    for _ in 0..400 {
        let shot = shooter.shot_harm(
            &arrow(),
            &bearer,
            ((from, at, Heading::EAST), true),
            &mut rng,
        );
        if shot.blocked {
            assert_eq!(shot.hit.harm.0, 0);
            assert!(shot.hit.shield.is_some() && shot.hit.struck.is_none());
            blocked += 1;
        } else {
            hit += 1;
        }
    }
    assert!(blocked > hit, "{blocked} blocked, {hit} hit");
}

#[test]
fn a_scorpion_mans_shield_covers_its_upper_body() {
    let attributes = Attributes::all(100);
    let none = Skills::default();
    let shooter = fighter(&attributes, &none, None);
    let bearer = Fighter {
        form: None,
        kind: CreatureKind::ScorpionMan,
        ..fighter(&attributes, &none, Some(shield(Family::Round, 6000)))
    };
    let (chance, _) = bearer.shot_block_chance(&arrow(), &shooter, Sector::Front, false);
    assert!(chance > 0);
}

#[test]
fn a_shield_covers_by_the_bearers_own_size() {
    let attributes = Attributes::all(100);
    let none = Skills::default();
    let shooter = fighter(&attributes, &none, None);
    let chance = |kind: CreatureKind, size| {
        let held = HeldShield {
            size,
            ..shield(Family::Round, 6360)
        };
        let bearer = Fighter {
            form: None,
            kind,
            ..fighter(&attributes, &none, Some(held))
        };
        (bearer.shot_block_chance(&arrow(), &shooter, Sector::Front, false)).0
    };
    let own = |kind: CreatureKind| chance(kind, kind.def().size);
    let human = own(CreatureKind::Human);
    // Made for them, it covers a small person about as well: better, as
    // goblins and halflings are narrower for their height, dwarves broader.
    assert!(own(CreatureKind::Goblin) > human);
    assert!(own(CreatureKind::Halfling) > human);
    assert!(own(CreatureKind::Dwarf) > human * 3 / 4);
    let minotaur = own(CreatureKind::Minotaur);
    assert!(minotaur < human && minotaur > human / 2, "{minotaur}");
    // A Medium one covers more of a small person, less of a large one.
    assert!(chance(CreatureKind::Dwarf, Size::Medium) > own(CreatureKind::Dwarf));
    assert!(chance(CreatureKind::Minotaur, Size::Medium) < minotaur);
}
