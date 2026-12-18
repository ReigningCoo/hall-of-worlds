//! A hireling's own skill sheet (companions' home plan PR 4, owner
//! 2026-12-17: "Real skill sheet"): rolled once from its kind, job, quality
//! and seed, then saved with it and practised by doing, as a player's is.
//! Its job gives the skills that job leans on, its quality scales them, and
//! everyone knows one craft from before they were hired, for the crafts
//! hirelings will run. Pets and escortees have none (Claude's choice): pets
//! fight by their race, escortees are never saved.

use crate::creature::CreatureKind;
use crate::item::Quality;
use crate::rng::Seed;
use crate::skill::{SkillId, Skills, practice_for};

use super::Job;
use super::board::quality_percent;

/// What every hireling knows besides its job's (as a percentage at Common,
/// before the roll): keeping its feet and its eyes open.
const EVERYONE: [(&str, u32); 2] = [("athletics/dodging", 10), ("survival/observation", 10)];

/// The crafts one may have learned before being hired: every sub-skill of
/// one of these (Claude's guess at the list).
pub const CRAFTS: [&str; 9] = [
    "crafting/smithing",
    "crafting/leatherwork",
    "crafting/tailoring",
    "crafting/woodwork",
    "crafting/cooking",
    "crafting/alchemy",
    "crafting/jewellery",
    "crafting/glassblowing",
    "crafting/pottery",
];

/// Each sub-skill of the craft a hireling knows, as a percentage at Common.
pub const CRAFT_PERCENT: u32 = 10;

/// The skills a job leans on, each as a percentage at Common before the roll
/// (Claude's first guesses): the type of its weapon rather than one weapon,
/// as a check counts every level of the path.
pub fn job_skills(job: Job) -> &'static [(&'static str, u32)] {
    match job {
        Job::Archer => &[
            ("combat/ranged/bow", 30),
            ("combat/melee/knife", 10),
            ("survival/tracking", 10),
        ],
        Job::Guardian => &[
            ("combat/melee/sword", 25),
            ("combat/melee/defence/sword", 20),
            ("combat/melee/defence/roundshield", 25),
            ("combat/melee/defence/kiteshield", 15),
        ],
        Job::Skirmisher => &[
            ("combat/melee/shortsword", 30),
            ("combat/melee/defence/shortsword", 15),
            ("athletics/dodging", 20),
            ("stealth/sneaking", 15),
        ],
        Job::Berserker => &[
            ("combat/melee/axe", 30),
            ("combat/melee/defence/axe", 10),
            ("athletics/weighttraining", 15),
            ("survival/tolerance", 10),
        ],
        Job::Healer => &[
            ("magic/divine/healing", 30),
            ("magic/form/touch", 15),
            ("combat/melee/staff", 10),
        ],
        Job::Caster => &[
            ("magic/arcane/fire", 25),
            ("magic/form/missile", 20),
            ("combat/melee/dagger", 10),
        ],
        Job::Warder => &[
            ("magic/divine/warding", 30),
            ("magic/divine/blessing", 20),
            ("magic/form/surround", 15),
        ],
    }
}

/// A percentage scaled by quality: twice its attribute percent (Poor 80%,
/// Common 100%, Legendary 140%).
fn by_quality(percent: u32, quality: Quality) -> u32 {
    let scale = (100 + 2 * quality_percent(quality)).max(0) as u32;
    percent * scale / 100
}

/// The sheet of a hireling of `kind` hired for `job` (none for one from
/// before jobs), of `quality`, its body rolled from `seed`: its kind's
/// starting skills, its job's and everyone's each practised to its
/// percentage scaled by quality and moved up to 15% either way, and every
/// sub-skill of one craft. The same seed always rolls the same sheet.
pub fn roll_skills(kind: CreatureKind, job: Option<Job>, quality: Quality, seed: Seed) -> Skills {
    let mut rng = seed.derive("hireling skills").rng();
    let mut skills = Skills::starting(kind);
    let own = job.map_or(&[][..], job_skills);
    for &(path, percent) in EVERYONE.iter().chain(own) {
        let Some(id) = SkillId::find(path) else {
            continue;
        };
        let rolled = by_quality(percent, quality) * rng.range_u64(85, 116) as u32 / 100;
        skills.practise(id, practice_for(rolled));
    }
    let craft = CRAFTS[rng.range_u64(0, CRAFTS.len() as u64) as usize];
    if let Some(craft) = SkillId::find(craft) {
        for &sub in craft.children() {
            skills.practise(sub, practice_for(by_quality(CRAFT_PERCENT, quality)));
        }
    }
    skills
}

/// Raises `sheet` to at least what `other` knows, node by node: a hireling's
/// sheet taking in the skills its rolled magic casts with, so every spell it
/// knows still passes `spell::check` by its sheet.
pub fn take_in(sheet: &mut Skills, other: &Skills) {
    for (id, practice) in other.known() {
        let have = sheet.practice(id);
        if practice > have {
            sheet.practise(id, practice - have);
        }
    }
}
