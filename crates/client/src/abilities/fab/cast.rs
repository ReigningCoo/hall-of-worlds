//! Cast ▸ in the menu of choices: the spells on the action bar that can go
//! at this creature (a first where with no filter, or Enemy for one
//! unfriendly, Friend for anyone else), in bar order, greyed when they can't
//! be cast now and out of reach when too far.

use bevy::prelude::*;
use shared::ability::{BAR_SLOTS, BarThing};
use shared::sheet::Feeling;
use shared::spell::{Spell, auto_name};

use super::super::approach::Reaching;
use super::super::own_bar::OwnBar;
use super::super::peace::Peace;
use super::super::spells::{can_cast, hand_aim, spell_of};
use super::{CAST, CAST_SLOT, creature, icon_name};
use crate::character::CharacterSheet;
use crate::common::{
    FabCategory, FabIcon, FabItem, FabMenu, FabState, MAGIC_ICON, Other, OwnVitals, Wording,
    fab_slot, spell_icon,
};
use crate::inventory::Carried;

/// Whether a spell can go at someone: it starts with a where, and its
/// filters let it hit them.
pub(super) fn suits(spell: &Spell, enemy: bool) -> bool {
    spell.first_where().is_some_and(|step| {
        let filters = step.filters;
        !filters.any() || if enemy { filters.enemy } else { filters.friend }
    })
}

/// Offers Cast ▸ on a creature, with the bar's spells for them.
#[allow(clippy::too_many_arguments)]
pub(in crate::abilities) fn offer_cast(
    mut menu: ResMut<FabMenu>,
    (bar, sheet, carried): (Res<OwnBar>, Res<CharacterSheet>, Res<Carried>),
    (vitals, time, peace): (Res<OwnVitals>, Res<Time>, Res<Peace>),
    (reaching, others, wording): (Reaching, Query<&Other>, Res<Wording>),
) {
    let Some(id) = creature(&menu, FabCategory::Creature) else {
        return;
    };
    let enemy = others
        .iter()
        .any(|other| other.id == id && other.feeling == Feeling::Unfriendly);
    let now = time.elapsed_secs_f64();
    let mut items = Vec::new();
    for (index, slot) in bar.0.slots[..BAR_SLOTS].iter().enumerate() {
        let Some(BarThing::Spell(key)) = slot.map(|slot| slot.thing) else {
            continue;
        };
        let Some(kept) = sheet.0.spellbook.by_key(key) else {
            continue;
        };
        let spell = &kept.spell;
        if !suits(spell, enemy) || spell_of(key, &sheet.0).is_none() {
            continue;
        }
        let state = if !can_cast(key, &sheet.0, (&vitals, now), peace.0) {
            FabState::Unable("Can't cast it now".to_owned())
        } else {
            let thing = (BarThing::Spell(key), Some(spell));
            let aim = hand_aim(spell, Some(id));
            match reaching.approach_for(thing, aim, (&sheet.0, &carried.0)) {
                Some(_) => FabState::OutOfReach("Too far".to_owned()),
                None => FabState::Ready,
            }
        };
        let name = (kept.name.clone()).unwrap_or_else(|| auto_name(spell, &wording.0));
        let icon = FabIcon::Icon(icon_name(spell_icon(spell)));
        let item = FabItem::new(format!("{CAST_SLOT}{index}"), icon, name, index as u16);
        items.push(item.in_group(CAST).with_state(state));
    }
    let group = FabItem::new(
        CAST,
        FabIcon::Icon(icon_name(MAGIC_ICON)),
        "Cast",
        fab_slot::CAST,
    );
    menu.offer(match items.is_empty() {
        true => group.with_state(FabState::Unable("No spells on the bar for them".to_owned())),
        false => group,
    });
    for item in items {
        menu.offer(item);
    }
}
