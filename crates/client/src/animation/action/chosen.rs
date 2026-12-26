//! Which move an ability is acted out with, and by which limb: by what is held
//! (`common::Wield`) and the body, a beast by its natural weapons.

use shared::ability::Ability;
use shared::blade::Family as Blade;
use shared::blunt::Family as Blunt;
use shared::body::{Role, Side};
use shared::combat::{Natural, WeaponType};
use shared::creature::CreatureKind;

use crate::animation::gait::Body;
use crate::common::Acting;
use crate::common::wield::{Held, Wield};

/// A move, as seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::animation) enum Move {
    /// A cut swept across from high on the weapon's side.
    Slash,
    /// A point driven straight forwards.
    Thrust,
    /// A blow brought down from over the head.
    Overhead,
    /// A fist driven forwards, the other kept up.
    Punch,
    Kick,
    /// The head darting forwards: teeth, a beak, horns, tusks.
    Bite,
    /// A foreleg raised and raked down.
    Claw,
    /// A trailing tail whipped up over the back and its barb driven down in front.
    Sting,
    /// The shield raised before the body (Defend).
    Guard,
    /// The shield driven forwards.
    Bash,
}

/// A move with the limb that makes it, and whether the other hand helps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::animation) struct Chosen {
    pub moves: Move,
    pub side: Side,
    pub both: bool,
}

/// How an ability is acted out by this body holding these, `None` if it isn't
/// (yet: ranged, casting and activities come in later PRs).
pub(in crate::animation) fn choose(
    acting: &Acting,
    held: &[Wield],
    body: &Body,
    kind: Option<CreatureKind>,
) -> Option<Chosen> {
    let shield = held.iter().find(|wield| wield.held == Held::Shield);
    let shield_side = shield.map_or(Side::Left, |wield| wield.side);
    let one = |moves, side| Chosen {
        moves,
        side,
        both: false,
    };
    match acting.ability {
        Ability::Defend => Some(one(Move::Guard, shield_side)),
        Ability::Bash => Some(one(Move::Bash, shield_side)),
        Ability::Kick if !body.legs.is_empty() => Some(one(Move::Kick, Side::Right)),
        Ability::Attack => Some(attack(acting.nth, held, body, kind)),
        _ => None,
    }
}

/// A blow: with a weapon held (two taking turns), else a punch, else a
/// beast's own.
fn attack(nth: u32, held: &[Wield], body: &Body, kind: Option<CreatureKind>) -> Chosen {
    let weapons: Vec<(Side, WeaponType, bool)> = (held.iter())
        .filter_map(|wield| match wield.held {
            Held::Weapon { weapon, two_handed } => Some((wield.side, weapon, two_handed)),
            _ => None,
        })
        .collect();
    if let Some(&(side, weapon, both)) = weapons.get(nth as usize % weapons.len().max(1)) {
        return Chosen {
            moves: with_weapon(weapon),
            side,
            both,
        };
    }
    let side = if nth.is_multiple_of(2) {
        Side::Right
    } else {
        Side::Left
    };
    let one = |moves| Chosen {
        moves,
        side,
        both: false,
    };
    if !body.arms.is_empty() {
        return one(Move::Punch);
    }
    let forelegs = (body.legs.iter())
        .any(|leg| matches!(leg.role, Role::Foreleg | Role::JointedLeg) && !leg.upper);
    match kind.map(|kind| kind.natural_attack(u64::from(nth))) {
        Some(Natural::Claws | Natural::Hooves | Natural::Foot) if forelegs => one(Move::Claw),
        Some(Natural::Spurs | Natural::Foot) => one(Move::Kick),
        Some(Natural::Sting) if body.trails => one(Move::Sting),
        _ => one(Move::Bite),
    }
}

/// How a weapon is swung: points thrust, edges slash, heads come down.
fn with_weapon(weapon: WeaponType) -> Move {
    match weapon {
        WeaponType::Blade(Blade::Knife | Blade::Dagger | Blade::Spear) => Move::Thrust,
        WeaponType::Blade(Blade::ShortSword | Blade::Sword | Blade::LongSword | Blade::Axe) => {
            Move::Slash
        }
        WeaponType::Blade(Blade::Polearm) => Move::Overhead,
        WeaponType::Blunt(Blunt::Fist) => Move::Punch,
        WeaponType::Blunt(Blunt::Stick) => Move::Slash,
        WeaponType::Blunt(_) => Move::Overhead,
    }
}

#[cfg(test)]
mod tests;
