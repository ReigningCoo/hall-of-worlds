//! Which sound a blow, a shot or a death makes (sound effects plan PR 5), as
//! keys: a swing by the weapon held, a shot loosed by its family, a hit by the
//! way it harmed and what it met. Fallback in the banks carries a key with no
//! sound of its own to its parent (`combat.hit.cut.hard` to `combat.hit.cut`).

use shared::ability::Ability;
use shared::combat::{HarmKind, Struck, WeaponType};
use shared::protocol::Landed;
use shared::ranged::Family;
use shared::vitals::Points;

use crate::common::wield::{Held, Wield};

/// Hardness (steel 100) above which armour met sounds hard rather than soft:
/// leather and cloth at or under it, metal over it.
const SOFT_HARDNESS: u16 = 40;

/// What a blow met where it landed: bare flesh, soft armour (cloth,
/// leather) or hard (metal), or not known (what others wear isn't kept as
/// items on the client).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Met {
    Unknown,
    Flesh,
    Soft,
    Hard,
}

impl Met {
    /// What the outermost armour over the place, of this hardness, sounds
    /// like; none there is flesh.
    pub(super) fn of(hardness: Option<u16>) -> Self {
        match hardness {
            None => Self::Flesh,
            Some(hard) if hard <= SOFT_HARDNESS => Self::Soft,
            Some(_) => Self::Hard,
        }
    }

    const fn key(self) -> Option<&'static str> {
        match self {
            Self::Unknown => None,
            Self::Flesh => Some("flesh"),
            Self::Soft => Some("soft"),
            Self::Hard => Some("hard"),
        }
    }
}

/// The sound of starting an ability, by what is held: a swing by the weapon
/// (`combat.swing.blade.sword`), a punch, kick or bash, a bow drawn or a sling
/// whirled (`combat.draw.bow`). None for abilities that aren't fighting
/// (spells sound by their cast).
pub(super) fn start_key(ability: Ability, held: &[Wield]) -> Option<String> {
    let key = match ability {
        Ability::Attack => match held.iter().find_map(weapon_of) {
            Some(weapon) => format!("combat.swing.{}", weapon_key(weapon)),
            None => "combat.swing.unarmed".to_owned(),
        },
        Ability::Kick => "combat.swing.kick".to_owned(),
        Ability::Trample => "combat.swing.trample".to_owned(),
        Ability::Bash => "combat.swing.bash".to_owned(),
        Ability::Defend => "combat.defend".to_owned(),
        Ability::RangedAttack => match held.iter().find_map(ranged_of) {
            Some(family) => format!("combat.draw.{}", family_key(family)),
            None => "combat.draw".to_owned(),
        },
        _ => return None,
    };
    Some(key)
}

/// The sound of a shot or throw leaving, by what was held to loose it:
/// `combat.loose.bow`, `combat.loose.dart` (a throw), else `combat.loose`.
pub(super) fn loose_key(held: &[Wield]) -> String {
    match held.iter().find_map(ranged_of) {
        Some(family) => format!("combat.loose.{}", family_key(family)),
        None => "combat.loose".to_owned(),
    }
}

/// The sounds of an ability landing: a hit (`hit_key`), and over it a
/// critical's own; a shot stopped by a shield; reaching nobody. None for the
/// rest (a spell's steps sound by their effects; crafts end quietly).
pub(super) fn landed_keys(landed: &Landed, met: Met) -> Vec<String> {
    match *landed {
        Landed::Hit {
            harm,
            struck,
            critical,
            kind,
            ..
        } => hit_keys(harm == Points::ZERO, struck, critical, kind, met),
        Landed::Blocked => vec!["combat.block".to_owned()],
        Landed::Fizzled => vec!["combat.miss".to_owned()],
        _ => Vec::new(),
    }
}

/// A hit's sounds: a blow by the way it harmed and what it met
/// (`combat.hit.cut.hard`, or `combat.hit.cut` not knowing, `.glance` after it when armour kept all of it
/// off, `combat.hit` struck as a whole), poison's and bleeding's own
/// (`combat.harm.poison`, `combat.harm.bleed`), none for a spell's harm
/// (its effect sounds); `combat.critical` as well on a critical.
pub(super) fn hit_keys(
    nothing: bool,
    struck: Option<Struck>,
    critical: bool,
    kind: HarmKind,
    met: Met,
) -> Vec<String> {
    let mut keys = Vec::new();
    match kind {
        HarmKind::Blow => {
            let mut key = match struck {
                Some(struck) => match met.key() {
                    Some(met) => format!("combat.hit.{}.{met}", damage_key(struck)),
                    None => format!("combat.hit.{}", damage_key(struck)),
                },
                None => "combat.hit".to_owned(),
            };
            if nothing {
                key.push_str(".glance");
            }
            keys.push(key);
        }
        HarmKind::Poison => keys.push("combat.harm.poison".to_owned()),
        HarmKind::Bleed => keys.push("combat.harm.bleed".to_owned()),
        HarmKind::Magic => {}
    }
    if critical {
        keys.push("combat.critical".to_owned());
    }
    keys
}

fn damage_key(struck: Struck) -> &'static str {
    use shared::combat::DamageType::*;
    match struck.damage {
        Cut => "cut",
        Stab => "stab",
        Blunt => "blunt",
    }
}

fn weapon_of(wield: &Wield) -> Option<WeaponType> {
    match wield.held {
        Held::Weapon { weapon, .. } => Some(weapon),
        _ => None,
    }
}

fn ranged_of(wield: &Wield) -> Option<Family> {
    match wield.held {
        Held::Ranged(family) => Some(family),
        _ => None,
    }
}

/// A weapon's part of a key: blade or blunt, then its family
/// (`blade.sword`, `blunt.mace`), from its skill key.
pub(super) fn weapon_key(weapon: WeaponType) -> String {
    let kind = if weapon.is_blade() { "blade" } else { "blunt" };
    format!("{kind}.{}", weapon.key())
}

/// A ranged family's part of a key.
pub(super) const fn family_key(family: Family) -> &'static str {
    match family {
        Family::Bow => "bow",
        Family::Crossbow => "crossbow",
        Family::Sling => "sling",
        Family::Dart => "dart",
        Family::Club => "club",
        Family::Boomerang => "boomerang",
        Family::Bolas => "bolas",
        Family::Net => "net",
        Family::Lasso => "lasso",
        Family::Blowgun => "blowgun",
        Family::SpearThrower => "spear_thrower",
    }
}
