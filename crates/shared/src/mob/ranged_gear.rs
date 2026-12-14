//! What mobs shoot with (ranged weapons plan PR 9): the people kinds that
//! would carry a bow, a sling, a crossbow or a blowgun, rolled apart from the
//! rest of their gear so nothing else they start with changes, and how much
//! ammunition each carries for it.

use super::Seed;
use crate::creature::CreatureKind;
use crate::item::{Drop, ItemKind, Quality, roll_drop};
use crate::ranged::{Ammo, RangedForm};

/// Where the rolls for a mob's ranged weapon start, clear of its other
/// gear's (`gear::GEAR_ROLLS`).
const RANGED_ROLLS: i64 = 1500;

/// The ranged weapons a kind may start with: its chance, in 100, and the
/// kinds it could be with how much each weighs. First guesses.
pub(super) fn ranged_gear_of(kind: CreatureKind) -> Option<(u64, &'static [(ItemKind, u64)])> {
    use ItemKind::{Blowgun, Bow, Crossbow, Sling, ThrowingDart};
    match kind {
        CreatureKind::Goblin => Some((35, &[(Sling, 3), (Bow, 2)])),
        CreatureKind::Kobold => Some((35, &[(Sling, 3), (Blowgun, 2)])),
        CreatureKind::Orc => Some((30, &[(Bow, 3), (Crossbow, 1)])),
        CreatureKind::Centaur => Some((60, &[(Bow, 1)])),
        CreatureKind::Birdfolk => Some((70, &[(Sling, 3), (ThrowingDart, 2)])),
        _ => None,
    }
}

/// A mob's ranged weapon, if it rolls one (`band`: its placed band's key,
/// whose own weapons come first): put before the rest of its gear,
/// so it is held before any blade.
pub(super) fn roll_ranged_gear(
    roll: &impl Fn(i64) -> u64,
    kind: CreatureKind,
    band: Option<&str>,
) -> Option<(ItemKind, Option<Quality>)> {
    let (chance, kinds) = match band.and_then(super::outlaw_gear::band_ranged_of) {
        Some(own) => own,
        None => ranged_gear_of(kind)?,
    };
    let mut rng = Seed::new(roll(RANGED_ROLLS)).rng();
    if rng.range_u64(0, 100) >= chance {
        return None;
    }
    let table: Vec<Drop> = Quality::ALL
        .iter()
        .flat_map(|&quality| {
            kinds.iter().map(move |&(kind, weight)| Drop {
                quality,
                kind,
                weight,
            })
        })
        .collect();
    roll_drop(&mut rng, &table)
}

/// The ammunition a mob carries for `weapon`, and how many: what it shoots
/// first, half a sheaf of arrows or so. `None` for what is thrown itself.
pub fn mob_ammo(weapon: &RangedForm) -> Option<(ItemKind, u32)> {
    let ammo = *weapon.ammo().first()?;
    let count = match ammo {
        Ammo::Arrow => 12,
        Ammo::Bolt => 10,
        Ammo::BlowgunDart | Ammo::ClayPellet => 10,
        Ammo::SpearThrowerDart => 4,
        _ => 15,
    };
    Some((ammo.kind(), count))
}
