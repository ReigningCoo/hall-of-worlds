//! Identify ▸ in the menu of choices on an item (FAB menu on items PR 2,
//! owner 2026-12-17): every spell in the spellbook with an Identify step
//! (`spell::has_identify`), Conceal too, one alone a plain button; offered
//! on items carried, worn or lying in reach, greyed as Cast ▸ greys (and out
//! of reach for one lying further off). Picked, it is cast at the item
//! (`SpellbookAsk::CastAtItem`): its Identify lands on the item, the rest of
//! it on the caster.

use bevy::prelude::*;
use shared::ability::BarThing;
use shared::id::Id;
use shared::spell::{BookSpell, SpellKey, auto_name, has_identify};

use super::super::manual::Manual;
use super::super::spells::{ask_cast_at_item, can_cast};
use super::super::use_ability::ASK_WAIT;
use super::icon_name;
use crate::character::CharacterSheet;
use crate::common::{
    FabCategory, FabChosen, FabIcon, FabItem, FabMenu, FabState, FabThing, OwnAbility, OwnVitals,
    Wording, fab_slot, spell_icon,
};
use crate::connection::ToServer;
use crate::inventory::GroundInReach;

/// The group item, and each spell's key before its `SpellKey`.
const IDENTIFY: &str = "item.identify";
const IDENTIFY_SPELL: &str = "item.identify.";

/// The item the menu is about, if it is carried, worn or on the ground.
fn item_of(menu: &FabMenu) -> Option<(Id, bool)> {
    let target = menu.target()?;
    let own = target.has(FabCategory::OwnItem);
    if !(own || target.has(FabCategory::GroundItem)) {
        return None;
    }
    match target.thing {
        FabThing::Item(id) => Some((id, own)),
        _ => None,
    }
}

/// A spell's name: its own, or the automatic one.
fn name_of(kept: &BookSpell, wording: &Wording) -> String {
    (kept.name.clone()).unwrap_or_else(|| auto_name(&kept.spell, &wording.0))
}

/// Offers Identify ▸ on an item, with the spellbook's Identify spells.
pub(in crate::abilities) fn offer_identify(
    mut menu: ResMut<FabMenu>,
    (sheet, vitals, time): (Res<CharacterSheet>, Res<OwnVitals>, Res<Time>),
    (ground, wording): (Res<GroundInReach>, Res<Wording>),
) {
    let Some((id, own)) = item_of(&menu) else {
        return;
    };
    let in_reach = own || ground.0.iter().any(|lying| lying.id == id);
    let now = time.elapsed_secs_f64();
    let spells: Vec<&BookSpell> = (sheet.0.spellbook.iter())
        .filter(|kept| has_identify(&kept.spell))
        .collect();
    if spells.is_empty() {
        return;
    }
    let alone = spells.len() == 1;
    for (index, kept) in spells.into_iter().enumerate() {
        let key = SpellKey::of(&kept.spell);
        // Cast at an item it lands on the caster, so The Way Inn allows it.
        let state = if !can_cast(key, &sheet.0, (&vitals, now), false) {
            FabState::Unable("Can't cast it now".to_owned())
        } else if !in_reach {
            FabState::Unable("Out of reach".to_owned())
        } else {
            FabState::Ready
        };
        let icon = FabIcon::Icon(icon_name(spell_icon(&kept.spell)));
        let key = format!("{IDENTIFY_SPELL}{}", key.0);
        let item = match alone {
            true => FabItem::new(key, icon, name_of(kept, &wording), fab_slot::IDENTIFY),
            false => {
                let item = FabItem::new(key, icon, name_of(kept, &wording), index as u16);
                item.in_group(IDENTIFY)
            }
        };
        menu.offer(item.with_state(state));
    }
    if !alone {
        let icon = FabIcon::Icon("lorc/magnifying-glass");
        menu.offer(FabItem::new(IDENTIFY, icon, "Identify", fab_slot::IDENTIFY));
    }
}

/// A spell picked: cast at the item in its turn (`ask_at_item`).
pub(in crate::abilities) fn identify_chosen(
    mut chosen: MessageReader<FabChosen>,
    mut manual: ResMut<Manual>,
) {
    for chosen in chosen.read() {
        let FabThing::Item(item) = chosen.target.thing else {
            continue;
        };
        let Some(key) = chosen.key.strip_prefix(IDENTIFY_SPELL) else {
            continue;
        };
        let Ok(key) = key.parse() else {
            continue;
        };
        manual.at_item = Some((SpellKey(key), item));
    }
}

/// Asks for the spell to be cast at an item as soon as the player can act
/// and none of theirs is still going: the server casts no other meanwhile.
pub(in crate::abilities) fn ask_at_item(
    time: Res<Time>,
    mut manual: ResMut<Manual>,
    mut own: ResMut<OwnAbility>,
    mut to_server: MessageWriter<ToServer>,
) {
    let now = time.elapsed_secs_f64();
    if manual.at_item.is_none() || own.casting || own.is_busy(now) {
        return;
    }
    if let Some((spell, item)) = manual.at_item.take() {
        ask_cast_at_item(spell, item, now, &mut own, &mut to_server);
        manual.sent = Some(BarThing::Spell(spell));
        manual.sent_until = now + ASK_WAIT;
    }
}
