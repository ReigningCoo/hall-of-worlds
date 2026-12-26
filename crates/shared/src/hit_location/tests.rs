use super::*;
use crate::body::Side;
use crate::combat::{Body, Weapon};
use crate::creature::{CreatureKind, Location, Size};
use crate::facing::Heading;
use crate::spot::Spot;

fn one(parts: &[HitPart], kind: PartKind, side: Option<Side>) -> HitPart {
    *parts
        .iter()
        .find(|part| part.kind == kind && part.side == side)
        .unwrap_or_else(|| panic!("{kind:?} {side:?}"))
}

/// `attacker` (with a weapon this long) against `target`, `apart` units east of
/// it and facing it (west), on ground `rise` units higher.
fn approach(
    attacker: CreatureKind,
    weapon_mm: u32,
    target: CreatureKind,
    apart: i64,
    rise: i32,
) -> (Vec<Reached>, Approach) {
    let weapon = Weapon {
        length_mm: weapon_mm,
        ..Weapon::UNARMED
    };
    let size = |kind: CreatureKind| kind.def().size;
    let from = Body {
        at: Spot { x: apart, y: 0 },
        height: 0,
        size: size(attacker),
        high: false,
        swims: false,
    };
    let to = Body {
        at: Spot { x: 0, y: 0 },
        height: rise,
        size: size(target),
        high: false,
        swims: false,
    };
    let striker = Striker::of_kind(attacker).expect("laid out");
    let approach = Approach::new(striker, &from, &weapon, &to, Heading::EAST);
    (reachable(&hit_parts(target), &approach), approach)
}

fn find(reached: &[Reached], kind: PartKind) -> Option<Reached> {
    reached.iter().find(|r| r.part.kind == kind).copied()
}

#[test]
fn every_kind_has_sensible_places() {
    for kind in CreatureKind::ALL {
        let parts = hit_parts(kind);
        assert!(!parts.is_empty(), "{kind:?}");
        for part in &parts {
            assert!(
                part.size > 0 && part.low >= 0 && part.low <= part.high,
                "{kind:?} {part:?}"
            );
        }
        // An ooze or a slime is one mass, and nothing else; a floating eye a
        // ball round its eye.
        let headless = matches!(
            kind,
            CreatureKind::Ooze | CreatureKind::Slime | CreatureKind::FloatingEye
        );
        assert_eq!(
            parts.iter().any(|p| p.kind == PartKind::Head),
            !headless,
            "{kind:?} has a head"
        );
    }
}

#[test]
fn a_person_has_every_place_on_both_sides() {
    let parts = hit_parts(CreatureKind::Human);
    for kind in [
        PartKind::Head,
        PartKind::Face,
        PartKind::Neck,
        PartKind::Chest,
        PartKind::Belly,
        PartKind::Back,
        PartKind::Waist,
    ] {
        one(&parts, kind, None);
    }
    for side in Side::BOTH {
        for kind in [
            PartKind::Shoulder,
            PartKind::UpperArm,
            PartKind::Forearm,
            PartKind::Hand,
            PartKind::Thigh,
            PartKind::Knee,
            PartKind::Shin,
            PartKind::Foot,
        ] {
            one(&parts, kind, Some(side));
        }
    }
    let (head, chest, foot) = (
        one(&parts, PartKind::Head, None),
        one(&parts, PartKind::Chest, None),
        one(&parts, PartKind::Foot, Some(Side::Left)),
    );
    assert!(head.low > chest.high - 100 && chest.low > foot.high);
    assert!(PartKind::Head.damage() > PartKind::Chest.damage());
    assert!(PartKind::Chest.damage() > PartKind::Hand.damage());
    assert_eq!(PartKind::Forearm.location(), Location::Arms);
    assert_eq!(PartKind::Hand.location(), Location::Hands);
}

#[test]
fn beasts_and_taurs_have_their_own_places() {
    let horse = hit_parts(CreatureKind::Horse);
    one(&horse, PartKind::HindLower, Some(Side::Left));
    one(&horse, PartKind::ForeFoot, Some(Side::Right));
    one(&horse, PartKind::Flank, Some(Side::Left));
    assert_eq!(one(&horse, PartKind::Tail, None).facing, Facing::Rear);
    assert_eq!(PartKind::HindUpper.location(), Location::Hindlegs);
    let chicken = hit_parts(CreatureKind::Chicken);
    one(&chicken, PartKind::Wing, Some(Side::Left));
    // A wyvern's wings are what it stands on in front.
    let wyvern = hit_parts(CreatureKind::Wyvern);
    let wing = one(&wyvern, PartKind::Wing, Some(Side::Right));
    assert_eq!(wing.low, 0);
    assert!(!wyvern.iter().any(|part| part.kind == PartKind::ForeFoot));
    // A centaur: a person's arms and head above a horse's legs.
    let centaur = hit_parts(CreatureKind::Centaur);
    let face = one(&centaur, PartKind::Face, None);
    one(&centaur, PartKind::Hand, Some(Side::Right));
    one(&centaur, PartKind::HindFoot, Some(Side::Left));
    assert!(face.low > one(&horse, PartKind::Back, None).high);
}

#[test]
fn stretches_along_limbs_follow_each_other() {
    let (upper, fore) = (
        PartKind::UpperArm.along().unwrap(),
        PartKind::Forearm.along().unwrap(),
    );
    assert!(upper.from > 0 && upper.to == fore.from && fore.to == WHOLE_LIMB);
    let (thigh, knee, shin) = (
        PartKind::Thigh.along().unwrap(),
        PartKind::Knee.along().unwrap(),
        PartKind::Shin.along().unwrap(),
    );
    assert!(
        thigh.from == 0 && thigh.to == knee.from && knee.to == shin.from && shin.to == WHOLE_LIMB
    );
    assert_eq!(fore.share_under(fore), WHOLE_LIMB);
    assert_eq!(upper.share_under(fore), 0);
    assert_eq!(PartKind::Chest.along(), None);
}

#[test]
fn sectors_go_by_the_way_the_target_faces() {
    let at = Spot { x: 0, y: 0 };
    let from = |x, y| Sector::of(Heading::EAST, at, Spot { x, y });
    assert_eq!(from(100, 0), Sector::Front);
    assert_eq!(from(100, 50), Sector::Front);
    assert_eq!(from(-100, 0), Sector::Rear);
    // Facing east, south (+y) is on the right hand.
    assert_eq!(from(0, 100), Sector::Flank(Side::Right));
    assert_eq!(from(0, -100), Sector::Flank(Side::Left));
    assert_eq!(Sector::of(Heading::EAST, at, at), Sector::Front);
}

#[test]
fn facing_hides_the_far_places() {
    let horse = hit_parts(CreatureKind::Horse);
    let seen = |sector: Sector, kind, side| sector.sees(&one(&horse, kind, side));
    assert!(
        !seen(Sector::Front, PartKind::HindLower, Some(Side::Left)),
        "no rear leg from in front"
    );
    assert!(!seen(Sector::Front, PartKind::Tail, None));
    assert!(
        !seen(Sector::Rear, PartKind::Face, None),
        "no face from behind"
    );
    assert!(seen(Sector::Rear, PartKind::HindLower, Some(Side::Left)));
    assert!(seen(Sector::Front, PartKind::ForeLower, Some(Side::Left)));
    // From the left flank, the right legs are behind the body.
    let left = Sector::Flank(Side::Left);
    assert!(seen(left, PartKind::HindLower, Some(Side::Left)));
    assert!(!seen(left, PartKind::HindLower, Some(Side::Right)));
    assert!(seen(left, PartKind::Face, None) && seen(left, PartKind::Tail, None));
    let person = hit_parts(CreatureKind::Human);
    assert!(!Sector::Rear.sees(&one(&person, PartKind::Chest, None)));
    assert!(!Sector::Front.sees(&one(&person, PartKind::Back, None)));
}

#[test]
fn people_reach_each_others_heads_but_stoop_for_their_feet() {
    let (reached, _) = approach(CreatureKind::Human, 0, CreatureKind::Human, 240, 0);
    let head = find(&reached, PartKind::Head).expect("the head");
    assert!(!head.lunge && head.natural);
    assert!(find(&reached, PartKind::Chest).is_some_and(|r| r.natural));
    assert!(
        find(&reached, PartKind::Back).is_none(),
        "faced from in front"
    );
    assert!(
        find(&reached, PartKind::Foot).is_none(),
        "fists don't reach the feet"
    );
    let shin = find(&reached, PartKind::Shin).expect("bending to the shins");
    assert!(shin.lunge && !shin.natural);
    // A sword reaches the feet, but out of the natural zone.
    let (armed, _) = approach(CreatureKind::Human, 900, CreatureKind::Human, 240, 0);
    let foot = find(&armed, PartKind::Foot).expect("the feet");
    assert!(!foot.natural);
    assert!(
        !find(&armed, PartKind::Thigh).unwrap().natural,
        "legs are out of the zone"
    );
    let shares = size_shares(&armed);
    assert!(shares.iter().sum::<u32>() <= 1000 && shares.iter().sum::<u32>() > 975);
}

#[test]
fn a_giant_bends_to_a_person_and_a_kobold_reaches_its_legs() {
    let (reached, _) = approach(CreatureKind::Giant, 0, CreatureKind::Human, 300, 0);
    let head = find(&reached, PartKind::Head).expect("a giant reaches a head by bending");
    assert!(head.lunge && !head.natural);
    assert!(
        reached.iter().all(|r| !r.natural),
        "everything on a person is below a giant's hips"
    );
    let (reached, _) = approach(CreatureKind::Kobold, 300, CreatureKind::Giant, 300, 0);
    assert!(find(&reached, PartKind::Head).is_none() && find(&reached, PartKind::Chest).is_none());
    assert!(find(&reached, PartKind::Shin).is_some_and(|r| r.natural));
    assert!(find(&reached, PartKind::Knee).is_some());
    // Small creatures reach each other's heads.
    let (reached, _) = approach(CreatureKind::Kobold, 0, CreatureKind::Kobold, 200, 0);
    assert!(find(&reached, PartKind::Head).is_some_and(|r| r.natural));
    let size = Size::Small;
    assert!(CreatureKind::Kobold.def().size <= size);
}

#[test]
fn higher_ground_brings_the_feet_up() {
    // A metre and a quarter higher: the head is past a fist's reach, the feet
    // at the attacker's chest.
    let (reached, _) = approach(CreatureKind::Human, 0, CreatureKind::Human, 240, 160);
    assert!(find(&reached, PartKind::Head).is_none());
    assert!(find(&reached, PartKind::Foot).is_some_and(|r| !r.lunge));
}

#[test]
fn at_the_edge_of_reach_only_what_sticks_out() {
    let (_, full) = approach(CreatureKind::Human, 900, CreatureKind::Human, 240, 0);
    let at_edge = |slack: u64| {
        let mut edge = full;
        edge.distance = edge.reach - slack;
        reachable(&hit_parts(CreatureKind::Human), &edge)
    };
    let edge = at_edge(0);
    assert!(find(&edge, PartKind::Hand).is_some_and(|r| !r.lunge));
    assert!(find(&edge, PartKind::Chest).is_none() && find(&edge, PartKind::Head).is_none());
    let lunging = at_edge(EDGE_UNITS - LUNGE_UNITS);
    assert!(find(&lunging, PartKind::Chest).is_some_and(|r| r.lunge && !r.natural));
    let near = at_edge(EDGE_UNITS);
    assert!(find(&near, PartKind::Chest).is_some_and(|r| !r.lunge && r.natural));
}

#[test]
fn snakes_are_struck_along_their_coils_never_underneath() {
    for kind in [
        CreatureKind::Viper,
        CreatureKind::Python,
        CreatureKind::Wyrm,
    ] {
        let parts = hit_parts(kind);
        let kinds: Vec<_> = parts.iter().map(|part| part.kind).collect();
        for wanted in [
            PartKind::Chest,
            PartKind::Flank,
            PartKind::Back,
            PartKind::Head,
            PartKind::Tail,
        ] {
            assert!(kinds.contains(&wanted), "{kind:?} {wanted:?}");
        }
        for never in [PartKind::Belly, PartKind::Rump, PartKind::Leg] {
            assert!(!kinds.contains(&never), "{kind:?} {never:?}");
        }
        // Everything is low, near the ground, if less so on a wyrm, thick as a barrel.
        let low = if kind == CreatureKind::Wyrm { 900 } else { 400 };
        assert!(parts.iter().all(|part| part.high < low), "{kind:?}");
    }
}

#[test]
fn oozes_and_slimes_have_one_place_and_any_blow_reaches_it() {
    for kind in [CreatureKind::Ooze, CreatureKind::Slime] {
        let parts = hit_parts(kind);
        assert_eq!(parts.len(), 1, "{kind:?}");
        let mass = parts[0];
        assert_eq!(mass.kind, PartKind::Mass);
        assert_eq!((mass.low, mass.facing), (0, Facing::All));
        let (reached, _) = approach(CreatureKind::Human, 800, kind, 300, 0);
        assert!(find(&reached, PartKind::Mass).is_some(), "{kind:?}");
    }
    // An ooze stands tall, a slime lies low.
    assert!(hit_parts(CreatureKind::Ooze)[0].high > 1000);
    assert!(hit_parts(CreatureKind::Slime)[0].high < 250);
}

#[test]
fn a_floating_eye_is_a_ball_hovering_round_its_eye() {
    let parts = hit_parts(CreatureKind::FloatingEye);
    assert_eq!(parts.len(), 2);
    let ball = one(&parts, PartKind::Mass, None);
    let eye = one(&parts, PartKind::Eye, None);
    // Both well off the ground, the eye in the ball's middle, from in front.
    assert!(ball.low >= 900 && ball.facing == Facing::All, "{ball:?}");
    assert!(eye.low > ball.low && eye.high < ball.high, "{eye:?}");
    assert_eq!(eye.facing, Facing::Front);
    assert!(PartKind::Eye.damage() > PartKind::Mass.damage());
    // A person reaches it, with a sword and with fists.
    let (reached, _) = approach(CreatureKind::Human, 800, CreatureKind::FloatingEye, 400, 0);
    assert!(find(&reached, PartKind::Mass).is_some());
    let (reached, _) = approach(CreatureKind::Human, 0, CreatureKind::FloatingEye, 300, 0);
    assert!(find(&reached, PartKind::Mass).is_some());
}
