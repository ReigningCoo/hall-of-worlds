//! A mob's magic, a hireling's by its job (hireling jobs, owner 2026-12-17):
//! a spell job always casts, in its job's style, whatever its band; anyone
//! else's magic rolls as `MobMagic::of_member`'s. Rolled from the id each
//! time, so it stays true to the job whenever the hireling is made.
//!
//! A hireling with a spellbook (companions' home plan PR 5) casts from it
//! instead: written once from that rolled magic (`hireling_book`), then its
//! own, and read by its own sheet, so only what its Magic skills unlock, as
//! a player's (`MobMagic::from_book`).

use shared::behaviour::Member;
use shared::companion::Job;
use shared::grimoire::{Grimoire, MagicStyle, MobMagic, Role, book_of};
use shared::id::Id;
use shared::skill::Skills;
use shared::spell::Spellbook;

use super::super::Mob;
use super::CompanionBody;
use super::made::owners_band;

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

/// The spellbook hireling `id` of `owner`, made as `body`, starts with: the
/// spells its job and id roll; empty when it rolls none.
pub(crate) fn hireling_book(
    grimoire: &Grimoire,
    (id, owner): (Id, Id),
    body: CompanionBody,
) -> Spellbook {
    let member = Member {
        kind: body.kind,
        band: owners_band(owner),
    };
    magic_of(member, body.job, id, grimoire).map_or_else(Spellbook::empty, |magic| book_of(&magic))
}

/// The roles of what can be cast from `book` with `sheet`: for its kit.
pub(crate) fn book_roles(book: &Spellbook, sheet: &Skills, grimoire: &Grimoire) -> Vec<Role> {
    let magic = MobMagic::from_book(book, MagicStyle::Generalist, sheet, grimoire);
    (magic.iter())
        .flat_map(|magic| magic.spells.iter())
        .flat_map(|known| known.roles.iter().copied())
        .collect()
}

impl Mob {
    /// Its magic: a hireling's from its spellbook, by its sheet; else by its
    /// job, band and kind. A hireling without a book yet casts its rolled
    /// magic with its own sheet (companions' home plan PR 4).
    pub(crate) fn magic(&self, grimoire: &Grimoire) -> Option<MobMagic> {
        let job = self.companion.as_ref().and_then(|tie| tie.job);
        let rolled = magic_of(self.member(), job, self.id, grimoire);
        if let Some(book) = self
            .companion
            .as_ref()
            .and_then(|tie| tie.spellbook.as_ref())
        {
            let style = (rolled.as_ref().map(|magic| magic.style))
                .or(job.and_then(Job::magic).map(|(style, _)| style))
                .unwrap_or(MagicStyle::Generalist);
            let skills = self
                .sheet()
                .or(rolled.as_ref().map(|magic| &magic.skills))?;
            return MobMagic::from_book(book, style, skills, grimoire);
        }
        let mut magic = rolled?;
        if let Some(sheet) = self.sheet() {
            magic.skills = sheet.clone();
            let node = shared::skill::SkillId::find("magic");
            magic.magic_percent = node.map_or(magic.magic_percent, |id| sheet.percent(id));
        }
        Some(magic)
    }
}
