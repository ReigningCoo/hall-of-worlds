//! What each script does, as data over the mob brains (companions plan
//! PR 12): weights and switches the server's scorer, archers, casters and
//! drinking read, so a new, more specialised script is a new row here.
//! Hand-written first guesses (Claude's, to check).

use super::Script;
use crate::grimoire::MagicStyle;

/// One script's weights and switches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptDef {
    /// The spells it likes, by role (`MagicStyle::weight`), whatever style
    /// its magic was rolled with.
    pub style: MagicStyle,
    /// Added to its race's courage (0 to 100) before morale moves it.
    pub courage: i16,
    /// Being knocked out and getting up mid-fight doesn't shake it.
    pub fearless: bool,
    /// Keeps its enemy at a range while shooting or casting from afar,
    /// stepping back as archers and casters do; else it stands and shoots.
    pub keeps_range: bool,
    /// Goes after no enemy further than this many cells from its owner
    /// (when its owner is on the level and seen): it stays by them. One that
    /// follows its owner has a leash whatever its script.
    pub leash: Option<i64>,
    /// Added to attacking an enemy already fighting someone else on its
    /// side: going round to flank them.
    pub flank: i32,
}

impl ScriptDef {
    /// The row for `script`.
    pub const fn of(script: Script) -> Self {
        match script {
            Script::Archer => Self {
                style: MagicStyle::Generalist,
                courage: -10,
                fearless: false,
                keeps_range: true,
                leash: None,
                flank: 0,
            },
            Script::Healer => Self {
                style: MagicStyle::Healer,
                courage: -20,
                fearless: false,
                keeps_range: true,
                leash: Some(6),
                flank: 0,
            },
            Script::Guardian => Self {
                style: MagicStyle::Warder,
                courage: 15,
                fearless: false,
                keeps_range: false,
                leash: Some(3),
                flank: 0,
            },
            Script::Berserker => Self {
                style: MagicStyle::Striker,
                courage: 100,
                fearless: true,
                keeps_range: false,
                leash: None,
                flank: 0,
            },
            Script::Caster => Self {
                style: MagicStyle::Striker,
                courage: -20,
                fearless: false,
                keeps_range: true,
                leash: None,
                flank: 0,
            },
            Script::Skirmisher => Self {
                style: MagicStyle::Hexer,
                courage: 0,
                fearless: false,
                keeps_range: false,
                leash: None,
                flank: 30,
            },
            // Hireling jobs (owner, 2026-12-17): by its owner like a
            // Healer, a little bolder, liking Ward and Bless spells.
            Script::Warder => Self {
                style: MagicStyle::Warder,
                courage: -10,
                fearless: false,
                keeps_range: true,
                leash: Some(4),
                flank: 0,
            },
        }
    }

    /// `courage` (0 to 100) with this script's shift.
    pub fn courage_with(self, courage: u8) -> u8 {
        (i16::from(courage) + self.courage).clamp(0, 100) as u8
    }
}
