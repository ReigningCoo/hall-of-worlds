//! A mob's magic, a hireling's by its job (hireling jobs, owner 2026-12-17):
//! a spell job always casts, in its job's style, whatever its band; anyone
//! else's magic rolls as `MobMagic::of_member`'s. Rolled from the id each
//! time, so it stays true to the job whenever the hireling is made.

use shared::behaviour::Member;
use shared::companion::Job;
use shared::grimoire::{Grimoire, MobMagic};
use shared::id::Id;

use super::super::Mob;

/// The magic of mob `id`, a `member` of its band, hired for `job` if it was.
pub(crate) fn magic_of(
    member: Member,
    job: Option<Job>,
    id: Id,
    grimoire: &Grimoire,
) -> Option<MobMagic> {
    match job.and_then(Job::magic) {
        Some(style) => MobMagic::of_job(member.kind, style, id, grimoire),
        None => MobMagic::of_member(member, id, grimoire),
    }
}

impl Mob {
    /// Its magic: a hireling's by its job, else its band's and kind's. A
    /// hireling casts with its own sheet (companions' home plan PR 4), which
    /// took in what its magic was rolled with, so its spells still pass.
    pub(crate) fn magic(&self, grimoire: &Grimoire) -> Option<MobMagic> {
        let job = self.companion.as_ref().and_then(|tie| tie.job);
        let mut magic = magic_of(self.member(), job, self.id, grimoire)?;
        if let Some(sheet) = self.sheet() {
            magic.skills = sheet.clone();
            let node = shared::skill::SkillId::find("magic");
            magic.magic_percent = node.map_or(magic.magic_percent, |id| sheet.percent(id));
        }
        Some(magic)
    }
}
