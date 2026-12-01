//! Combat: fighting, a level deeper than the rest as attacks happen far more often.
//! Under melee, the third level is the type of weapon and the fourth the weapon itself
//! (`combat/melee/longsword/longsword`, `combat/melee/shortsword/khopesh`), and
//! fighting with no weapon is `combat/melee/unarmed/<kind of creature>` (owner,
//! 2026-11-06); `combat/melee/dual` is fighting with a weapon in each hand.
//! Defending is under melee too (`defence.rs`). A first draft, for the owner to
//! change.

use crate::blade::Family;
use crate::blunt::Family as Blunt;
use crate::sheet::Attribute;
use crate::sheet::Attribute::{Agility, Empathy, Perception, Strength, Toughness};

use super::super::draft::{Draft, Filled, branch, filled, leaf, rusting};
use super::super::rust::Rust;
use super::defence::DEFENCE;

/// A blunt weapon type, its weapons filled in from `blunt::weapon_names`.
const fn blunt(
    key: &'static str,
    name: &'static str,
    leans: &'static [Attribute],
    family: Blunt,
) -> Draft {
    filled(key, name, leans, Filled::BluntWeapons(family))
}

// Weapon skills rust when set aside, all of them through Melee (owner, 2026-11-08).
const MELEE: Draft = rusting(
    branch(
        "melee",
        "Melee",
        &[Strength, Agility],
        &[
            filled(
                "unarmed",
                "Unarmed",
                &[Strength, Agility, Toughness],
                Filled::Kinds,
            ),
            filled("knife", "Knife", &[Agility], Filled::Weapons(Family::Knife)),
            filled(
                "dagger",
                "Dagger",
                &[Agility],
                Filled::Weapons(Family::Dagger),
            ),
            filled(
                "shortsword",
                "Short Sword",
                &[Agility, Strength],
                Filled::Weapons(Family::ShortSword),
            ),
            filled("sword", "Sword", &[], Filled::Weapons(Family::Sword)),
            filled(
                "longsword",
                "Longsword",
                &[Strength, Agility],
                Filled::Weapons(Family::LongSword),
            ),
            filled("axe", "Axe", &[Strength], Filled::Weapons(Family::Axe)),
            filled(
                "spear",
                "Spear",
                &[Agility, Strength],
                Filled::Weapons(Family::Spear),
            ),
            filled(
                "polearm",
                "Polearm",
                &[Strength],
                Filled::Weapons(Family::Polearm),
            ),
            // Blunt weapons (blunt weapons plan PR 2, owner 2026-12-01): chain
            // and cord weapons with no handle, and short sticks, their own.
            blunt("club", "Club", &[Strength], Blunt::Club),
            blunt("mace", "Mace", &[Strength], Blunt::Mace),
            blunt("hammer", "Hammer", &[Strength], Blunt::Hammer),
            blunt("flail", "Flail", &[Strength, Agility], Blunt::Flail),
            blunt("chain", "Chain", &[Agility], Blunt::Chain),
            blunt("staff", "Staff", &[Agility], Blunt::Staff),
            blunt("stick", "Stick", &[Agility], Blunt::Stick),
            blunt("whip", "Whip", &[Agility], Blunt::Whip),
            // A weapon in each hand, taking turns: beside the weapon types so it can be
            // specialised like them (owner, 2026-11-07). Not a type to defend with.
            leaf("dual", "Dual Wielding", &[Agility]),
            // Kicking, by anyone with legs: shoves creatures, breaks doors.
            leaf("kick", "Kick", &[Strength, Agility]),
            DEFENCE,
        ],
    ),
    Rust::DISUSED,
);

const RANGED: Draft = branch(
    "ranged",
    "Ranged",
    &[Agility, Perception],
    &[
        branch(
            "thrown",
            "Thrown",
            &[Agility, Strength],
            &[
                leaf("knife", "Throwing Knife", &[]),
                leaf("axe", "Throwing Axe", &[]),
                leaf("javelin", "Javelin", &[]),
                leaf("stone", "Stone", &[]),
                // Ranged weapons plan PR 1: darts, clubs and boomerangs; spear-throwers
                // and entangling here too, though not strictly thrown (owner, 2026-11-30).
                leaf("dart", "Throwing Dart", &[]),
                leaf("club", "Throwing Club", &[Strength]),
                leaf("boomerang", "Boomerang", &[]),
                leaf("spearthrower", "Spear-thrower", &[Strength]),
                // Bolas, nets and lassos: a leaf, as the tree goes no deeper.
                leaf("entangling", "Entangling", &[]),
            ],
        ),
        branch(
            "bow",
            "Bow",
            &[],
            &[
                leaf("shortbow", "Shortbow", &[]),
                leaf("longbow", "Longbow", &[Strength, Perception]),
                leaf("recurve", "Recurve Bow", &[]),
            ],
        ),
        branch(
            "crossbow",
            "Crossbow",
            &[Perception],
            &[
                leaf("light", "Light Crossbow", &[]),
                leaf("heavy", "Heavy Crossbow", &[]),
            ],
        ),
        branch(
            "sling",
            "Sling",
            &[],
            &[
                leaf("sling", "Sling", &[]),
                leaf("staff", "Staff Sling", &[]),
            ],
        ),
        // Breath alone (owner, 2026-11-30).
        leaf("blowgun", "Blowgun", &[Perception]),
    ],
);

pub(in super::super) const COMBAT: Draft = branch(
    "combat",
    "Combat",
    &[Strength, Agility],
    &[
        MELEE,
        RANGED,
        leaf("anticipation", "Anticipation", &[Perception, Empathy]),
        branch(
            "armour",
            "Armour",
            &[Toughness],
            &[
                leaf("light", "Light Armour", &[Agility]),
                leaf("heavy", "Heavy Armour", &[Strength, Toughness]),
            ],
        ),
    ],
);
