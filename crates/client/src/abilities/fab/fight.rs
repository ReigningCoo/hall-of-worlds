//! Attack and Ranged Attack in the menu of choices, on anyone who can be
//! fought: greyed in The Way Inn or without the means, out of reach (or of
//! range) when too far, which walks there when picked.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::ranged::{clear_shot, shot_range};

use super::super::approach::Reaching;
use super::super::icons::icon_path;
use super::super::peace::Peace;
use super::{ATTACK, RANGED, creature, icon_name};
use crate::character::{CharacterSheet, WithBonuses};
use crate::common::{FabCategory, FabIcon, FabItem, FabMenu, FabState, fab_slot};
use crate::inventory::Carried;

/// Why an ability can't be used at all now, if it can't.
fn unable(ability: Ability, peace: Peace, usable: bool) -> Option<&'static str> {
    if peace.refuses(ability) {
        Some("No fighting here")
    } else if usable {
        None
    } else if ability == Ability::RangedAttack {
        Some("Nothing to shoot or throw")
    } else {
        Some("Can't attack now")
    }
}

fn item(key: &str, ability: Ability, slot: u16, state: FabState) -> FabItem {
    let icon = FabIcon::Icon(icon_name(icon_path(ability)));
    FabItem::new(key, icon, ability.name(), slot).with_state(state)
}

/// Offers Attack and Ranged Attack on a creature that can be fought.
pub(in crate::abilities) fn offer_fighting(
    mut menu: ResMut<FabMenu>,
    (carried, sheet, bonused): (Res<Carried>, Res<CharacterSheet>, Res<WithBonuses>),
    (peace, reaching): (Res<Peace>, Reaching),
) {
    let Some(id) = creature(&menu, FabCategory::Hostile) else {
        return;
    };
    let carrying = (&sheet.0, &carried.0);
    let attack = match unable(
        Ability::Attack,
        *peace,
        Ability::Attack.can_use(&carried.0, &sheet.0),
    ) {
        Some(why) => FabState::Unable(why.to_owned()),
        None => match reaching.approach_for((Ability::Attack.into(), None), Some(id), carrying) {
            Some(_) => FabState::OutOfReach("Too far".to_owned()),
            None => FabState::Ready,
        },
    };
    menu.offer(item(ATTACK, Ability::Attack, fab_slot::ATTACK, attack));
    let usable = Ability::RangedAttack.can_use(&carried.0, &sheet.0);
    let ranged = match unable(Ability::RangedAttack, *peace, usable) {
        Some(why) => FabState::Unable(why.to_owned()),
        None => {
            let strength = (bonused.0.as_ref()).unwrap_or(&sheet.0.attributes).strength;
            let range = shot_range(&carried.0, strength);
            let in_range = reaching
                .bodies(id)
                .zip(range)
                .is_none_or(|((me, them), range)| {
                    me.at.distance(them.at) <= range && clear_shot(reaching.level(), me.at, them.at)
                });
            match in_range {
                true => FabState::Ready,
                false => FabState::OutOfReach("Out of range".to_owned()),
            }
        }
    };
    menu.offer(item(
        RANGED,
        Ability::RangedAttack,
        fab_slot::RANGED,
        ranged,
    ));
}
