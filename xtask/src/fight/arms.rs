//! The weapons `cargo xtask fight` tries, blades and blunt.

use shared::blade::Family::{Dagger, Polearm, Sword};
use shared::blunt::Family::{Fist, Mace, Staff};
use shared::combat::{Split, Weapon, WeaponType, WeaponWear, Wielded};
use shared::item::Quality;

/// What one side fights with: a weapon in one hand or one in each.
pub(super) struct Arms {
    pub name: &'static str,
    pub wielded: Wielded,
    /// Dual wielding skill as a percentage, when there are two.
    pub dual: u32,
}

fn weapon(family: WeaponType, grams: u32, length_mm: u32, split: Split) -> Weapon {
    Weapon {
        family: Some(family),
        grams,
        length_mm,
        quality: Quality::Common,
        metal_tier: 2,
        pattern: None,
        skill: None,
        split,
        natural: None,
        loudness: shared::noise::Loudness::Ordinary,
        hidden: None,
        wear: WeaponWear::BARE,
    }
}

pub(super) fn arms() -> Vec<Arms> {
    let blade = |family| WeaponType::Blade(family);
    let blunt = |family| WeaponType::Blunt(family);
    let dagger = weapon(blade(Dagger), 300, 350, Split::new(400, 600, 0));
    let sword = weapon(blade(Sword), 1200, 1000, Split::new(600, 300, 100));
    let polearm = weapon(blade(Polearm), 2600, 2200, Split::new(400, 450, 150));
    // A flanged mace and a quarterstaff, split as `BluntForm::shares` has them.
    let mace = weapon(blunt(Mace), 1200, 700, Split::new(0, 50, 950));
    let staff = weapon(blunt(Staff), 1800, 1800, Split::new(0, 100, 900));
    // Brass knuckles: a punch by Unarmed, harder (blunt weapons plan PR 3).
    let knuckles = weapon(blunt(Fist), 300, 0, Split::BLUNT);
    let one = |name, main| Arms {
        name,
        wielded: Wielded {
            main,
            off: None,
            shield: None,
            slung: None,
        },
        dual: 0,
    };
    let two = |name, dual| Arms {
        name,
        wielded: Wielded {
            main: sword,
            off: Some(dagger),
            shield: None,
            slung: None,
        },
        dual,
    };
    vec![
        one("Bare hands", Weapon::UNARMED),
        one("Dagger (300 g)", dagger),
        one("Sword (1.2 kg)", sword),
        one("Polearm (2.6 kg)", polearm),
        one("Mace (1.2 kg)", mace),
        one("Staff (1.8 kg)", staff),
        one("Brass knuckles (300 g)", knuckles),
        two("Sword + dagger, untrained", 0),
        two("Sword + dagger, mastered", 100),
    ]
}
