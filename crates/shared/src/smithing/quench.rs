//! The quench (smithing plan PR 2, from the research): the Harden step
//! plunges a steel piece into its liquid, fastest to slowest brine, water,
//! oil (a potion as oil, leaving its weak bonus: `craft::Quench`). Faster is
//! harder but riskier: up to a third of quenches fail at no skill, fewer by
//! Precision. A failed quench lowers the piece's quality a step and leaves
//! it to be worked again (owner).

use super::PRECISION;
use crate::craft::{CERTAIN, Quench, moved};
use crate::herb::{skill_percent, skill_value};
use crate::item::{Item, Quality};
use crate::item_form::ItemForm;
use crate::skill::Skills;

/// Quality steps a quench that holds gives (Claude's first guess): brine
/// two, the rest one.
pub fn quench_steps(liquid: &Quench) -> i32 {
    match liquid {
        Quench::Brine => 2,
        Quench::Water | Quench::Oil | Quench::Potion(_) => 1,
    }
}

/// The chance it fails at no Precision, in hundredths of a percent: brine a
/// third, water a quarter, oil and potions less.
pub fn quench_risk(liquid: &Quench) -> u32 {
    match liquid {
        Quench::Brine => 3_300,
        Quench::Water => 2_500,
        Quench::Oil | Quench::Potion(_) => 1_500,
    }
}

/// Its chance of failing for a smith with `skills`, in hundredths of a
/// percent: the risk less Precision's share (none at 100%).
pub fn quench_fails(liquid: &Quench, skills: &Skills) -> u32 {
    let precision = skill_percent(skill_value(skills, PRECISION)).min(100);
    quench_risk(liquid) * (100 - precision) / 100
}

/// Whether the quench holds on the server's roll (0 to `CERTAIN` − 1).
pub fn quench_holds(fails: u32, roll: u32) -> bool {
    roll % CERTAIN >= fails
}

/// A piece whose quench failed: a step poorer (Poor stays Poor), its
/// materials' quality too (what the next finishing is planned from), to be
/// worked again from its blank as a new start.
pub fn quench_failed(piece: &mut Item) {
    let quality = piece.quality.unwrap_or(Quality::Common);
    piece.quality = Some(moved(quality, -1));
    if let Some(ItemForm::Work(work)) = &mut piece.form {
        work.materials = moved(work.materials, -1);
    }
}
