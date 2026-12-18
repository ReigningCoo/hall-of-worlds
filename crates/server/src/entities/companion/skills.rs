//! A hireling's own skill sheet on the server (companions' home plan PR 4):
//! rolled once from its job, quality and seed (`shared::companion::skills`)
//! and taking in the skills its rolled magic casts with, kept on its `Tie`,
//! used for its blows, shots and casts, and practised by them as a
//! player's is: at most one practice per skill every 5 seconds (`Windows`).
//! No rust: a hireling has no playtime of its own (Claude's choice). Marked
//! for its owner's save as gear is (`take_skills_change`).

use shared::behaviour::Member;
use shared::companion::skills::{roll_skills, take_in};
use shared::grimoire::Grimoire;
use shared::id::Id;
use shared::skill::{SkillId, Skills};

use super::super::Mob;
use super::CompanionBody;
use super::made::owners_band;
use crate::ServerWorld;
use crate::storage::SiteId;

/// The sheet of hireling `id` of `owner`, rolled as `body`, the first time
/// it is made: its job's and quality's, raised to what its magic knows.
pub(crate) fn hireling_sheet(
    grimoire: &Grimoire,
    (id, owner): (Id, Id),
    body: CompanionBody,
) -> Skills {
    let mut sheet = roll_skills(body.kind, body.job, body.quality, body.seed);
    let member = Member {
        kind: body.kind,
        band: owners_band(owner),
    };
    if let Some(magic) = super::magic_of(member, body.job, id, grimoire) {
        take_in(&mut sheet, &magic.skills);
    }
    sheet
}

impl Mob {
    /// Its own skill sheet: a hireling's; `None` for every other mob, which
    /// fights from the floor.
    pub(crate) fn sheet(&self) -> Option<&Skills> {
        self.companion.as_ref()?.skills.as_ref()
    }

    /// Practises `skills` by `amount` each, if it has a sheet: each at most
    /// once in 5 seconds, as a player's.
    pub(crate) fn practise(
        &mut self,
        skills: impl IntoIterator<Item = SkillId>,
        amount: u32,
        tick: u64,
    ) {
        let Some(tie) = self.companion.as_mut() else {
            return;
        };
        let Some(sheet) = tie.skills.as_mut() else {
            return;
        };
        for skill in skills {
            let amount = tie.practice.take(skill, amount, tick);
            if amount > 0 {
                sheet.practise(skill, amount);
                tie.skills_changed = true;
            }
        }
    }
}

impl ServerWorld {
    /// Practises mob `id`'s `skills` on `place`, if it is there with a sheet.
    pub(crate) fn practise_mob(
        &mut self,
        (place, id): ((SiteId, u32), Id),
        skills: impl IntoIterator<Item = SkillId>,
        (amount, tick): (u32, u64),
    ) {
        let population = self.populations.0.get_mut(&place);
        let mob = population.and_then(|p| p.mobs.iter_mut().find(|mob| mob.id == id));
        if let Some(mob) = mob {
            mob.practise(skills, amount, tick);
        }
    }

    /// Companion `id`'s sheet, if it was practised since last taken: for its
    /// owner's save.
    pub(crate) fn take_skills_change(&mut self, place: (SiteId, u32), id: Id) -> Option<Skills> {
        let tie = self.companion_mob_mut(place, id)?.companion.as_mut()?;
        if !std::mem::take(&mut tie.skills_changed) {
            return None;
        }
        tie.skills.clone()
    }
}
