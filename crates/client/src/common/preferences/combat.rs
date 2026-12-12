//! Fights' Gameplay settings (combat feedback plan PR 1).

use serde::{Deserialize, Serialize};

/// "Show Damage Numbers" (on unless turned off): harm and healing float up
/// over whoever took it (`damage_numbers`).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(default)]
pub struct CombatPrefs {
    pub damage_numbers: bool,
}

impl Default for CombatPrefs {
    fn default() -> Self {
        Self {
            damage_numbers: true,
        }
    }
}
