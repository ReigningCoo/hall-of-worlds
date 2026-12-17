//! Attack, Ranged Attack, Tame or a spell picked in the menu of choices: the
//! creature becomes the target and the ability is queued as if pressed
//! (`Manual`), walking into reach first as by hand. Ranged Attack, which never
//! walks by hand, walks into range here when out of it.

use bevy::prelude::*;
use shared::ability::{Ability, BAR_SLOTS, BarThing};
use shared::ranged::shot_range;

use super::super::approach::MARGIN;
use super::super::manual::Manual;
use super::super::own_bar::OwnBar;
use super::{ATTACK, CAST_SLOT, RANGED, TAME};
use crate::character::{CharacterSheet, WithBonuses};
use crate::common::{FabChosen, FabThing, Target};
use crate::inventory::Carried;
use crate::player::Approach;

/// What a key picked stands for.
fn thing_of(key: &str, bar: &OwnBar) -> Option<BarThing> {
    match key {
        ATTACK => Some(Ability::Attack.into()),
        RANGED => Some(Ability::RangedAttack.into()),
        TAME => Some(Ability::Tame.into()),
        _ => {
            let index: usize = key.strip_prefix(CAST_SLOT)?.parse().ok()?;
            let slot = bar.0.slots[..BAR_SLOTS].get(index)?.as_ref()?;
            matches!(slot.thing, BarThing::Spell(_)).then_some(slot.thing)
        }
    }
}

/// Queues what was picked at the creature, at the back unless already
/// waiting.
pub(in crate::abilities) fn take_chosen(
    mut chosen: MessageReader<FabChosen>,
    (bar, carried, sheet, bonused): (
        Res<OwnBar>,
        Res<Carried>,
        Res<CharacterSheet>,
        Res<WithBonuses>,
    ),
    (mut target, mut manual): (ResMut<Target>, ResMut<Manual>),
    mut approach: MessageWriter<Approach>,
) {
    for chosen in chosen.read() {
        let FabThing::Creature(id) = chosen.target.thing else {
            continue;
        };
        let Some(thing) = thing_of(&chosen.key, &bar) else {
            continue;
        };
        target.0 = Some(id);
        let strength = (bonused.0.as_ref()).unwrap_or(&sheet.0.attributes).strength;
        let range = shot_range(&carried.0, strength);
        match range.filter(|_| chosen.walk && chosen.key == RANGED) {
            // Into range first, then shot as by hand.
            Some(range) => {
                manual.queued.retain(|&one| one != thing);
                manual.queued.push_front(thing);
                manual.approaching = Some(id);
                approach.write(Approach {
                    target: id,
                    reach: range.saturating_sub(MARGIN),
                });
            }
            None if !manual.queued.contains(&thing) => manual.queued.push_back(thing),
            None => {}
        }
    }
}
