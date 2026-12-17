//! What mobs carry to block with (shields plan PR 9, owner 2026-12-01):
//! goblins hide shields, orcs wooden round ones, scorpion men bronze-faced
//! round ones (bestiary plan PR 2). Rolled apart from the rest
//! of their gear, as their ranged weapons are (`ranged_gear`), so nothing else
//! they start with changes. Town guards are to carry heaters once towns have
//! guards.

use super::Seed;
use crate::creature::CreatureKind;
use crate::item::{Item, ItemKind, Quality};
use crate::item_form::ItemForm;
use crate::material::Material;
use crate::rng::Rng;
use crate::shield::{Family, ShieldForm, roll_shield};

/// Where the roll for a mob's shield starts, clear of its other gear's
/// (`gear::GEAR_ROLLS`) and its ranged weapon's (`ranged_gear`).
const SHIELD_ROLLS: i64 = 1600;

/// The shield a kind may start with: its chance in 100, the family and what
/// its face is made of. First guesses.
pub(super) fn shield_gear_of(kind: CreatureKind) -> Option<(u64, Family, Material)> {
    match kind {
        CreatureKind::Goblin => Some((40, Family::Round, Material::Rawhide)),
        CreatureKind::Orc => Some((45, Family::Round, Material::Linden)),
        // Bestiary plan PR 2: round shields beside their spears.
        CreatureKind::ScorpionMan => Some((55, Family::Round, Material::Bronze)),
        _ => None,
    }
}

/// A mob's shield, if it rolls one: put after its weapons, so it goes in the
/// other hand (or, beside a two-handed weapon, on its back if it can).
pub(super) fn roll_shield_gear(
    roll: &impl Fn(i64) -> u64,
    kind: CreatureKind,
) -> Option<(ItemKind, Option<Quality>)> {
    let (chance, _, _) = shield_gear_of(kind)?;
    let mut rng = Seed::new(roll(SHIELD_ROLLS)).rng();
    if rng.range_u64(0, 100) >= chance {
        return None;
    }
    // Mostly plain work: a quarter of them better or worse.
    let quality = match rng.range_u64(0, 8) {
        0 => Quality::Poor,
        1 => Quality::Uncommon,
        _ => Quality::Common,
    };
    Some((ItemKind::Shield, Some(quality)))
}

/// Makes a new shield for a mob of `kind` into its kind's (a goblin's of hide,
/// an orc's of wood), at the size it was made for, from its own id as any
/// item's form is. `false`, leaving it as it was, for a kind with none.
pub fn give_mob_shield(item: &mut Item, kind: CreatureKind) -> bool {
    let Some((_, family, material)) = shield_gear_of(kind) else {
        return false;
    };
    give_shield(item, family, material)
}

/// As `give_mob_shield`, and for a kind with none of its own a wooden round
/// one (a Guardian hireling's, hireling jobs).
pub fn give_any_shield(item: &mut Item, kind: CreatureKind) -> bool {
    give_mob_shield(item, kind) || give_shield(item, Family::Round, Material::Linden)
}

fn give_shield(item: &mut Item, family: Family, material: Material) -> bool {
    let mut rng: Rng = item.id.seed().derive("item form").rng();
    let Some(form): Option<ShieldForm> =
        roll_shield(&mut rng, family, item.made.size, Some(material))
    else {
        return false;
    };
    item.form = Some(ItemForm::Shield(Box::new(form)));
    true
}

#[cfg(test)]
#[path = "shield_gear_tests.rs"]
mod tests;
