//! `GrimoireSpell`: one named spell in the grimoire, its roles and design.

use serde::{Deserialize, Serialize};

use super::Role;
use crate::skill::{SkillId, Skills};
use crate::spell::{Spell, Step, check};

/// One spell mobs may know: its key (a mod's entry of the same key replaces
/// the game's), what it is for, and its design, written as a player's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrimoireSpell {
    pub key: String,
    pub roles: Vec<Role>,
    pub spell: Spell,
}

impl GrimoireSpell {
    /// An error for a mod's author: a key not lower case, digits and `_`, no
    /// or repeated roles, or a design no caster could cast (`spell::check`
    /// with every skill at 100%).
    pub fn check(&self) -> Result<(), String> {
        let key = &self.key;
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_';
        if key.is_empty() || !key.chars().all(plain) {
            return Err(format!(
                "the spell key {key:?} is not lower case, digits and _"
            ));
        }
        if self.roles.is_empty() {
            return Err(format!("{key} has no roles"));
        }
        if (1..self.roles.len()).any(|at| self.roles[..at].contains(&self.roles[at])) {
            return Err(format!("{key} has a role twice"));
        }
        check(&self.spell, Some(&full_skills()))
            .map_err(|error| format!("{key} can't be cast: {error:?}"))
    }

    /// Whether it has this role.
    pub fn has(&self, role: Role) -> bool {
        self.roles.contains(&role)
    }

    /// The skill nodes its design uses: every effect's and every where's.
    pub fn skills_used(&self) -> Vec<SkillId> {
        let mut used = Vec::new();
        for step in &self.spell.steps {
            match step {
                Step::Where(step) => used.extend(step.parts().map(|part| part.place.skill())),
                Step::Effects(step) => {
                    used.extend(step.effects.iter().map(|(effect, _)| effect.skill()))
                }
            }
        }
        used.sort();
        used.dedup();
        used
    }
}

/// Every skill at 100%: what a design is checked against for a mod's author.
fn full_skills() -> Skills {
    let mut skills = Skills::default();
    skills.set_all(100);
    skills
}
