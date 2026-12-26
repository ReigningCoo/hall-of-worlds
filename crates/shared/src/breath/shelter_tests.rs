//! Shields against breath.

use super::*;
use crate::bonus::Raised;
use crate::combat::{Fighter, Guard, HeldShield, Split, Weapon, Wielded};
use crate::creature::{CreatureKind, Size};
use crate::hit_location::Sector;
use crate::id::Id;
use crate::item::Quality;
use crate::sheet::Attributes;
use crate::shield::Family;
use crate::vitals::Points;

fn past(face_cm2: Option<u32>, guard: u64, sector: Sector) -> u64 {
    let shield = face_cm2.map(|face_cm2| HeldShield {
        id: Id::for_test(1),
        family: Family::Round,
        grams: 4000,
        quality: Quality::Common,
        size: Size::Medium,
        face_cm2,
        bash: Split::BLUNT,
        hardness: 100,
        working: 1000,
    });
    let attributes = Attributes::all(100);
    let fighter = Fighter {
        form: None,
        kind: CreatureKind::Human,
        attributes: &attributes,
        skills: None,
        raised: Raised::default(),
        wielded: Wielded {
            main: Weapon::UNARMED,
            off: None,
            shield,
            slung: None,
        },
        guard: Guard {
            defence: guard,
            ..Guard::NONE
        },
        worn: &[],
    };
    fighter.breath_past_shield(sector)
}

#[test]
fn a_shield_shelters_from_the_front_and_more_when_raised() {
    let round = Some(5000);
    let front = past(round, 1000, Sector::Front);
    assert!(front < 1000);
    assert!(past(round, 1500, Sector::Front) < front, "guard raised");
    assert!(past(Some(1000), 1000, Sector::Front) > front, "smaller");
    assert_eq!(past(round, 1000, Sector::Rear), 1000);
    assert_eq!(past(None, 1500, Sector::Front), 1000);
}

#[test]
fn shield_and_resistance_never_take_off_more_than_three_quarters() {
    let before = Points::whole(40);
    let half = Points::whole(20);
    assert_eq!(sheltered(before, half, 1000), half);
    assert_eq!(sheltered(before, half, 750), Points::whole(15));
    assert_eq!(sheltered(before, half, 50), Points::whole(10));
    // Resisted further than that already: the shield adds nothing.
    let little = Points::whole(4);
    assert_eq!(sheltered(before, little, 50), little);
}
