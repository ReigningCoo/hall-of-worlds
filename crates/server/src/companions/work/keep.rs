//! A hireling's gear and sheet after work (`mending.rs`'s repairs at the
//! inn and the work its owner asks of it): on its mob while it stands on a
//! level, then saved from it, or straight into its save.

use shared::item::Inventory;
use shared::skill::SkillId;

use crate::ServerWorld;
use crate::connections::Client;

/// Hireling `i`'s `gear` after work and each skill practised by its amount.
pub(in crate::companions) fn keep_worked(
    client: &mut Client,
    world: &mut ServerWorld,
    i: usize,
    gear: Inventory,
    practised: &[(SkillId, u32)],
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
            for &(skill, amount) in practised {
                world.practise_mob((place, who), [skill], (amount, tick));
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
            if let Some(skills) = save.skills.as_mut() {
                for &(skill, amount) in practised {
                    skills.practise(skill, amount);
                }
            }
        }
    }
    client.unsaved = true;
}
