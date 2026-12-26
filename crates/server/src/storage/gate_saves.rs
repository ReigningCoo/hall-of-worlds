//! `gate-secret.ron` and `gates.ron`, the server's own, and what is saved of a
//! character's endgame.

use serde::{Deserialize, Serialize};
use shared::dark_gate::Relit;
use shared::rune::{KnownRunes, teach};
use shared::skill::Skills;
use std::collections::BTreeMap;

use super::{DeathsSave, GuardsSave, Storage};
use crate::saves::{LoadError, Save, SaveKey};

/// `gate-secret.ron`: the seed of everything players mustn't work out
/// (`dark_gates::secret`). Written once.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SecretSave {
    pub seed: u64,
}

/// Never its seed.
impl std::fmt::Debug for SecretSave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SecretSave(secret)")
    }
}

/// `gates.ron`: the gates players have relit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GatesSave {
    /// The last relighting on each planet, by its seed (`GateAddress::seed`).
    #[serde(default)]
    pub relit: BTreeMap<u32, Relit>,
    /// The void guards last met at each planet's dark gate, by its seed.
    #[serde(default)]
    pub guards: BTreeMap<u32, GuardsSave>,
    /// Ticks dev tools have moved every gate on by, past the action clock.
    #[serde(default)]
    pub skipped: u64,
}

/// What a character has done of the endgame, the same on every world.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndgameSave {
    /// They have finished the main story: dark gates work for them.
    #[serde(default)]
    pub won: bool,
    /// The runes known in a save from before each was a skill: only read, and
    /// moved to the skills as it is (`move_runes`).
    #[serde(default, rename = "runes", skip_serializing)]
    old_runes: KnownRunes,
    /// The relighting (`Relit::at`) each planet last taught them at, by its
    /// seed. Those whose hour is over are dropped at the next.
    #[serde(default)]
    pub learnt: BTreeMap<u32, u64>,
    /// The Hall gate their Astrolabe is set to (`GatePlace::number`), which
    /// they step out of The Way Inn opposite.
    #[serde(default)]
    pub astrolabe: Option<u32>,
    /// The tick of action time at which they have all their tries at the key
    /// beyond the Hall again (`shared::rune::try_key`).
    #[serde(default)]
    pub tries_whole: u64,
    /// Their deaths, as Garrick speaks of them.
    #[serde(default)]
    pub deaths: DeathsSave,
}

impl EndgameSave {
    /// As a new character's: nothing worth writing.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Teaches the runes an old save knew to the character's skills, where
    /// they are kept now.
    pub fn move_runes(&mut self, skills: &mut Skills) {
        for rune in std::mem::take(&mut self.old_runes).iter() {
            teach(skills, rune);
        }
    }
}

impl Storage {
    /// The server's secret, if it has one yet. A broken file is an error, and
    /// not put aside: only its host may give it up. What is in it stays out of
    /// the error.
    pub(crate) fn load_secret(&self) -> Result<Option<SecretSave>, String> {
        let Some(queue) = &self.queue else {
            return Ok(None);
        };
        match queue.read(&SaveKey::Secret) {
            Ok(Some(Save::Secret(save))) => Ok(Some(save)),
            Ok(_) => Ok(None),
            Err(LoadError::CantReach(error)) => Err(error),
            Err(LoadError::Broken(_)) => Err(
                "can't understand gate-secret.ron in the data folder: put it back from a \
                 backup, or delete it for a new one, which changes every planet's dark gate"
                    .into(),
            ),
        }
    }

    pub(crate) fn save_secret(&self, save: &SecretSave) {
        if let Some(queue) = &self.queue {
            queue.save(SaveKey::Secret, Save::Secret(save.clone()));
        }
    }

    /// The gates relit so far. A broken file is put aside, and none are.
    pub(crate) fn load_relit(&self) -> Result<GatesSave, String> {
        let Some(queue) = &self.queue else {
            return Ok(GatesSave::default());
        };
        match queue.load(&SaveKey::Gates)? {
            Some(Save::Gates(save)) => Ok(save),
            _ => Ok(GatesSave::default()),
        }
    }

    pub(crate) fn save_relit(&self, save: &GatesSave) {
        if let Some(queue) = &self.queue {
            queue.save(SaveKey::Gates, Save::Gates(save.clone()));
        }
    }
}
