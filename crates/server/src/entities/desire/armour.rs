//! Better armour or a better shield (mob combat abilities plan PR 7): a
//! piece that works well enough for it (`suited::works_for`) and keeps more
//! off where it goes than what it wears there now (`protection`, every kind
//! of blow), letting go of nothing but armour; a shield bigger than the one
//! it holds, or one for a free hand, letting go of nothing but a shield.

use shared::combat::{DamageType, HeldShield};
use shared::creature::Location;
use shared::item::{Item, ItemCategory, ItemKind};
use shared::protection::{expected_through, guards_at};
use shared::sheet::Attributes;

use super::super::suited::works_for;
use super::have::{Have, put_on};

/// How much more a piece must keep off, in percent, to be worth changing
/// for. Claude's first guess.
pub(super) const BETTER_BY: u64 = 5;
/// A blow's harm to measure armour by.
const HARM: u64 = 10_000;

/// Whether `item` is better armour, or a better shield, for a mob having
/// `have`.
pub(super) fn better_armour(have: &Have, item: &Item) -> bool {
    if !works_for(item, have.attributes) {
        return false;
    }
    if item.kind == ItemKind::Shield {
        return better_shield(have, item);
    }
    if item.kind.category() != ItemCategory::Armour {
        return false;
    }
    let Ok((after, off)) = put_on(&have.dressed(), item.clone()) else {
        return false;
    };
    if off
        .iter()
        .any(|off| off.kind.category() != ItemCategory::Armour)
    {
        return false;
    }
    let mut places = item.worn_locations();
    places.extend(off.iter().flat_map(Item::worn_locations));
    places.sort();
    places.dedup();
    let before = kept_off(have.worn, &places, have.attributes);
    let now = kept_off(&after.worn, &places, have.attributes);
    now > before && now * 100 > before * (100 + BETTER_BY)
}

/// How much of a blow of each kind the armour among `worn` keeps off at
/// each of `places`, added up.
fn kept_off(worn: &[Item], places: &[Location], attributes: &Attributes) -> u64 {
    let mut kept = 0;
    for &place in places {
        let guards = guards_at(worn, place, attributes);
        for kind in DamageType::ALL {
            kept += HARM - expected_through(&guards, kind, HARM).min(HARM);
        }
    }
    kept
}

/// Whether `item` (a shield) is better than the one it has, held or slung,
/// or it has none and a hand free for it.
fn better_shield(have: &Have, item: &Item) -> bool {
    let Some(new) = HeldShield::of(item) else {
        return false;
    };
    let own = [have.wielded.shield, have.wielded.slung];
    let own = own
        .into_iter()
        .flatten()
        .map(|shield| guarding(&shield))
        .max();
    if own.is_some_and(|own| guarding(&new) * 100 <= own * (100 + BETTER_BY)) {
        return false;
    }
    match put_on(&have.dressed(), item.clone()) {
        Ok((_, off)) => off.iter().all(|off| off.kind == ItemKind::Shield),
        Err(_) => false,
    }
}

/// How much a shield guards: its face by how well it works.
fn guarding(shield: &HeldShield) -> u64 {
    u64::from(shield.face_cm2) * u64::from(shield.working)
}
