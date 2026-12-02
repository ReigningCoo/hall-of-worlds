//! A product's quality (Alchemy plan): the purity of its doses as brewing had
//! it, plus whole steps from the sub-skills used when the chance is certain,
//! a step less for an old source, and the server's luck on success. The sums
//! themselves are every craft's (`shared::craft`).

use super::{AlchemySkills, Apparatus, CERTAIN};
use crate::craft::moved;
use crate::item::Quality;

/// Whole quality steps the sub-skills add: steps × the mean ∛ of the
/// sub-skills used (each apparatus once, `AlchemySkills::sub_root`) ÷ 10,
/// rounded down once (`craft::skill_steps`).
pub fn skill_steps(steps: u32, used: &[Apparatus], skills: AlchemySkills) -> u32 {
    let mut distinct: Vec<Apparatus> = used.to_vec();
    distinct.sort_unstable();
    distinct.dedup();
    let roots: Vec<u32> = distinct.iter().map(|&a| skills.sub_root(a)).collect();
    crate::craft::skill_steps(steps, &roots)
}

/// The least quality a process makes, what the preview shows: `purity`
/// (`brewing::quality` of the product), plus `skill_steps` only when `chance`
/// is at least `CERTAIN`, less a step for an old source.
pub fn least_quality(purity: Quality, chance: u32, skill_steps: u32, old: bool) -> Quality {
    let bonus = if chance >= CERTAIN {
        skill_steps as i32
    } else {
        0
    };
    moved(purity, bonus - i32::from(old))
}
