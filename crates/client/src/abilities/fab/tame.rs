//! Tame in the menu of choices (companions plan PR 8): on a creature that is
//! no one's companion and no other player, greyed by the shared rules
//! (`shared::companion::tame`) for one that can't be tamed or when nothing
//! it eats is carried; out of reach when too far, which walks there when
//! picked. Whether it is calm enough only the server knows.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::companion::tame::{Taming, food_for, tameable};

use super::super::approach::Reaching;
use super::super::icons::icon_path;
use super::{TAME, creature, icon_name};
use crate::character::CharacterSheet;
use crate::common::{
    Companioned, FabCategory, FabIcon, FabItem, FabMenu, FabState, Other, Wording, fab_slot,
};
use crate::inventory::Carried;

/// Why it can't be tamed by the player now, worded, if it can't.
fn unable(
    kind: shared::creature::CreatureKind,
    carried: &Carried,
    wording: &Wording,
) -> Option<String> {
    let why = match tameable(kind) {
        Err(why) => Taming::Untameable(why),
        Ok(()) if food_for(&carried.0, kind).is_none() => Taming::NoFood,
        Ok(()) => return None,
    };
    let words = wording.0.render(why.key(), &shared::lang::Args::new());
    Some(words.unwrap_or_else(|_| why.key().to_owned()))
}

/// Offers Tame on a creature that might be someone's pet.
pub(in crate::abilities) fn offer_tame(
    mut menu: ResMut<FabMenu>,
    (carried, sheet, wording): (Res<Carried>, Res<CharacterSheet>, Res<Wording>),
    others: Query<(&Other, Has<Companioned>)>,
    reaching: Reaching,
) {
    let Some(id) = creature(&menu, FabCategory::Creature) else {
        return;
    };
    let Some((other, _)) =
        (others.iter()).find(|(other, owned)| other.id == id && !owned && !other.player)
    else {
        return;
    };
    if !Ability::Tame.can_use(&carried.0, &sheet.0) {
        return;
    }
    let state = match unable(other.kind, &carried, &wording) {
        Some(why) => FabState::Unable(why),
        None => match reaching.approach_for(
            (Ability::Tame.into(), None),
            Some(id),
            (&sheet.0, &carried.0),
        ) {
            Some(_) => FabState::OutOfReach("Too far".to_owned()),
            None => FabState::Ready,
        },
    };
    let icon = FabIcon::Icon(icon_name(icon_path(Ability::Tame)));
    let item = FabItem::new(TAME, icon, Ability::Tame.name(), fab_slot::TAME);
    menu.offer(item.with_state(state));
}
