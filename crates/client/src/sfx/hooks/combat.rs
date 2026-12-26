//! Fights' hook keys, built from the functions the hooks use.

use shared::combat::{DamageType, HarmKind, Struck, WeaponType};
use shared::hit_location::PartKind;
use shared::ranged::Family;

use super::super::combat_keys::{Met, family_key, hit_keys, weapon_key};
use super::owned;

pub(super) fn combat_keys() -> Vec<String> {
    let mut keys = owned(&[
        "combat.swing.unarmed",
        "combat.swing.kick",
        "combat.swing.trample",
        "combat.swing.bash",
        "combat.defend",
        "combat.draw",
        "combat.loose",
        "combat.block",
        "combat.miss",
        "combat.killed",
        "combat.shot.land",
        "combat.shot.land.shatter",
        "combat.shot.holds",
    ]);
    let weapons = (shared::blade::Family::ALL
        .into_iter()
        .map(WeaponType::Blade))
    .chain(
        shared::blunt::Family::ALL
            .into_iter()
            .map(WeaponType::Blunt),
    );
    keys.extend(weapons.map(|weapon| format!("combat.swing.{}", weapon_key(weapon))));
    for family in Family::ALL {
        keys.push(format!("combat.draw.{}", family_key(family)));
        keys.push(format!("combat.loose.{}", family_key(family)));
    }
    for damage in DamageType::ALL {
        let struck = Some(Struck {
            part: PartKind::Head,
            side: None,
            damage,
        });
        for met in [Met::Unknown, Met::Flesh, Met::Soft, Met::Hard] {
            for nothing in [false, true] {
                keys.extend(hit_keys(nothing, struck, false, HarmKind::Blow, met));
            }
        }
    }
    for kind in [HarmKind::Blow, HarmKind::Poison, HarmKind::Bleed] {
        keys.extend(hit_keys(false, None, true, kind, Met::Unknown));
    }
    keys
}
