//! Hirelings mending their own things at The Way Inn (companions' home plan
//! PR 10): every hireling kept there or waiting in its owner's room, and
//! up, works on its repairs by its owner's playtime, wherever they are (only
//! while they play), one at a time by `shared::companion::mending`, with
//! tools and materials from its own pack or the owner's room chest
//! (`chest_pay::with_own_chest`). Each takes the time the durability rules
//! give; then its gear changes (on its mob while it stands in the room,
//! else in its save), the chest's borrowed things go back worn or used up,
//! and the sub-skill is practised on its sheet. An open Character panel
//! hears of it by `sheet::tell_sheets`.

use shared::companion::CompanionKind;
use shared::companion::mending::{Mended, mend, next_mending};
use shared::item::{Inventory, Item};
use shared::skill::{SkillId, Skills};

use super::chest_pay::with_own_chest;
use crate::connections::Client;
use crate::ids::new_id;
use crate::{ServerWorld, TICKS_PER_SECOND};

/// How often the work is looked at, in seconds: a repair takes at least
/// `durability::REPAIR_SECONDS` (5) anyway.
const EVERY_SECONDS: u64 = 5;
/// The most playtime counted at once (a stall), in seconds.
const MOST_SECONDS: u64 = 60;
/// Practice a repair gives its sub-skill, as a player's.
const MENDING_PRACTICE: u32 = 20;

/// Counts the client's playtime since last looked at onto each hireling at
/// the inn, and does every repair that has had its time.
pub(super) fn mend_at_inn(client: &mut Client, world: &mut ServerWorld, tick: u64) {
    let every = EVERY_SECONDS * TICKS_PER_SECOND as u64;
    let last = *client.companions.mend_clock.get_or_insert(tick);
    if tick < last + every {
        return;
    }
    client.companions.mend_clock = Some(tick);
    let gone = (tick - last).min(MOST_SECONDS * TICKS_PER_SECOND as u64);
    for i in 0..client.companions.kept.len() {
        let kept = &client.companions.kept[i];
        let save = &kept.save;
        let home = save.at_inn || save.waiting;
        if save.companion.kind != CompanionKind::Hireling || !home || save.out {
            client.companions.kept[i].mending = 0;
            continue;
        }
        client.companions.kept[i].mending += gone;
        work_on(client, world, i, tick);
    }
}

/// Hireling `i`'s next repair, done if it has had its time.
fn work_on(client: &mut Client, world: &mut ServerWorld, i: usize, tick: u64) {
    let who = client.companions.kept[i].save.companion.id;
    let (Some(gear), Some(skills)) = gear_and_sheet(client, world, i) else {
        client.companions.kept[i].mending = 0;
        return;
    };
    let chest = chest_items(client, world);
    let Some(plan) = next_mending(&gear, &chest, &skills) else {
        client.companions.kept[i].mending = 0;
        return;
    };
    let needs = plan.seconds * TICKS_PER_SECOND as u64;
    if client.companions.kept[i].mending < needs {
        return;
    }
    client.companions.kept[i].mending -= needs;
    let Some(done) = mend(&gear, &chest, &skills, &mut new_id) else {
        return;
    };
    // The chest's borrowed things back first: if it has gone, nothing is done.
    let back = |stored: &mut shared::chest::Stored| put_back(stored, &done);
    if !done.chest.is_empty() && with_own_chest(client, world, back) != Some(true) {
        return;
    }
    let skill = done.plan.method.sub_skill().and_then(SkillId::find);
    keep_mended(client, world, i, done.gear, skill, tick);
    bevy::log::debug!(
        "{}'s hireling {who:?} mended {:?} to {}",
        client.in_log(),
        done.plan.item,
        done.plan.now
    );
}

/// What lies in the client's room chest now (nothing without one).
fn chest_items(client: &mut Client, world: &mut ServerWorld) -> Vec<Item> {
    let mut items = Vec::new();
    let read = |stored: &mut shared::chest::Stored| {
        items = stored.items().cloned().collect();
        false
    };
    with_own_chest(client, world, read);
    items
}

/// The chest's borrowed things put back as they are now, worn or used up.
/// Whether they were all still there.
fn put_back(stored: &mut shared::chest::Stored, done: &Mended) -> bool {
    let all_there = (done.chest.iter()).all(|(id, _)| stored.items().any(|item| item.id == *id));
    if !all_there {
        return false;
    }
    for (id, after) in &done.chest {
        let at = stored.items.iter().position(|placed| placed.item.id == *id);
        let Some(at) = at else { continue };
        match after {
            Some(item) => stored.items[at].item = item.clone(),
            None => drop(stored.items.remove(at)),
        }
    }
    true
}

/// Hireling `i`'s gear and sheet as they are now: its mob's while it stands
/// in the room, else its save's.
fn gear_and_sheet(
    client: &Client,
    world: &ServerWorld,
    i: usize,
) -> (Option<Inventory>, Option<Skills>) {
    let save = &client.companions.kept[i].save;
    let mob = (world.escortee_at(save.companion.id))
        .and_then(|_| world.companion_view(save.companion.id));
    let gear = match mob {
        Some(view) => view.gear,
        None => save.gear.clone(),
    };
    (gear, save.skills.clone())
}

/// Hireling `i`'s gear after a repair and its sub-skill practised: on its
/// mob, then saved from it, or straight into its save.
fn keep_mended(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    gear: Inventory,
    skill: Option<SkillId>,
    tick: u64,
) {
    let who = client.companions.kept[i].save.companion.id;
    let save = &mut client.companions.kept[i].save;
    match world.escortee_at(who).map(|(place, _)| place) {
        Some(place) => {
            let set = world.change_companion_gear(place, who, |held| {
                *held = gear;
                Ok::<_, ()>(())
            });
            if set.is_none() {
                return;
            }
            if let Some(skill) = skill {
                world.practise_mob((place, who), [skill], (MENDING_PRACTICE, tick));
            }
            if let Some(gear) = world.take_gear_change(place, who) {
                save.gear = Some(gear);
            }
            if let Some(skills) = world.take_skills_change(place, who) {
                save.skills = Some(skills);
            }
        }
        None => {
            save.gear = Some(gear);
            if let (Some(skill), Some(skills)) = (skill, save.skills.as_mut()) {
                skills.practise(skill, MENDING_PRACTICE);
            }
        }
    }
    client.unsaved = true;
}

#[cfg(test)]
mod tests;
