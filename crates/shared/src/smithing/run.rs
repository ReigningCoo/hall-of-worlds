//! What smithing wastes and how long it takes (smithing plan PR 2; the
//! research's first guesses): forging loses scale, each fold more, grinding
//! a blade loses a tenth, casting a little (the sprues melted again);
//! raising, swaging, drawing and fitting lose nothing. A step takes about 20
//! to 90 s by the metal's weight, less with its sub-skills; mail far longer;
//! a fold and steel's tempering add to it.

use super::{Hardening, Step, hardening};
use crate::craft::sub_root;
use crate::material::Material;
use crate::skill::Skills;

/// Forging's scale, in percent a step (also a weld's heat).
pub const FORGE_WASTE_PERCENT: u32 = 3;
/// Each fold's, on top of the weld's.
pub const FOLD_WASTE_PERCENT: u32 = 2;
/// Grinding's, of a blade.
pub const SHARPEN_WASTE_PERCENT: u32 = 10;
/// Casting's, the sprues back as a smaller piece.
pub const FOUND_WASTE_PERCENT: u32 = 2;
/// The most a process wastes, however many folds.
pub const MOST_WASTE_PERCENT: u32 = 75;

/// The shortest and longest a step takes, in seconds, before skill.
pub const STEP_SECONDS: (u32, u32) = (20, 90);
/// Grams that add a second to a step's time, over the shortest.
pub const GRAMS_A_SECOND: u32 = 40;
/// Weaving mail (PR 9): every ring linked and riveted, far slower than any
/// other step, by the rings' grams: `MAIL_SECONDS` and a second a
/// `MAIL_GRAMS_A_SECOND`, at most `MOST_MAIL_SECONDS` (Claude's first guess:
/// a 1.2 kg coif 4 minutes, a 9 kg hauberk 17).
pub const MAIL_SECONDS: u32 = 120;
pub const MAIL_GRAMS_A_SECOND: u32 = 10;
pub const MOST_MAIL_SECONDS: u32 = 1800;
/// Drawing wire for rings: drawn about three times between anneals (the
/// research), so three times as long as a step.
pub const DRAW_TIMES: u32 = 3;
/// A fold's seconds.
pub const FOLD_SECONDS: u32 = 15;
/// Tempering after a quench.
pub const TEMPER_SECONDS: u32 = 30;
/// The least a step takes, however skilled.
pub const LEAST_STEP_SECONDS: u32 = 10;

impl Step {
    /// What it loses of the metal, in percent; `folds` for a weld.
    pub fn waste_percent(self, folds: u8) -> u32 {
        match self {
            Self::Forge => FORGE_WASTE_PERCENT,
            Self::Weld => FORGE_WASTE_PERCENT + FOLD_WASTE_PERCENT * u32::from(folds),
            Self::Sharpen => SHARPEN_WASTE_PERCENT,
            Self::Found => FOUND_WASTE_PERCENT,
            _ => 0,
        }
    }

    /// Its seconds on `grams` of metal before skill.
    pub fn first_seconds(self, grams: u32) -> u32 {
        let (least, most) = STEP_SECONDS;
        let seconds = (least + grams / GRAMS_A_SECOND).min(most);
        match self {
            Self::WeaveMail => (MAIL_SECONDS + grams / MAIL_GRAMS_A_SECOND).min(MOST_MAIL_SECONDS),
            Self::Draw => seconds * DRAW_TIMES,
            _ => seconds,
        }
    }

    /// Its seconds for a smith with `skills`: less twice the ∛ of each
    /// general sub-skill it draws on, never under `LEAST_STEP_SECONDS`.
    pub fn seconds(self, grams: u32, skills: &Skills) -> u32 {
        let less: u32 = self
            .skills()
            .iter()
            .map(|path| 2 * sub_root(skills, path))
            .sum();
        (self.first_seconds(grams).saturating_sub(less)).max(LEAST_STEP_SECONDS)
    }
}

/// The whole waste of `steps` on a piece, in percent, `folds` on a weld.
pub fn waste_percent(steps: &[Step], folds: u8) -> u32 {
    let waste: u32 = steps.iter().map(|step| step.waste_percent(folds)).sum();
    waste.min(MOST_WASTE_PERCENT)
}

/// A process's seconds on `grams` of `metal`: its steps', each fold's and a
/// quench-hardened metal's tempering.
pub fn run_seconds(steps: &[Step], metal: Material, grams: u32, folds: u8, skills: &Skills) -> u32 {
    let mut seconds: u32 = steps.iter().map(|step| step.seconds(grams, skills)).sum();
    if steps.contains(&Step::Weld) {
        seconds += FOLD_SECONDS * u32::from(folds);
    }
    if steps.contains(&Step::Harden) && hardening(metal) == Hardening::Quench {
        seconds += TEMPER_SECONDS;
    }
    seconds
}
