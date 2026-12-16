//! What everyone who sees a companion is told of it (`mob::EntityLook::companion`):
//! whose it is, what kind, and whether it lies knocked out.

use serde::{Deserialize, Serialize};

use super::CompanionKind;
use crate::id::Id;
use crate::lang::{Args, Lang, RenderError};

/// A companion as seen: its owner (their entity id and name), its kind, and
/// whether it is knocked out (drawn lying).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompanionLook {
    pub owner: Id,
    pub owner_name: String,
    pub kind: CompanionKind,
    pub out: bool,
}

impl CompanionLook {
    /// What the pointer names it: "Brindle, Ana's dog" for a pet (its
    /// creature's name, `creature`), "Tom, Ana's hireling", "Tom, escorted by
    /// Ana".
    pub fn hover(&self, name: &str, creature: &str, lang: &Lang) -> Result<String, RenderError> {
        let id = match self.kind {
            CompanionKind::Pet => "companion-hover-pet",
            CompanionKind::Hireling => "companion-hover-hireling",
            CompanionKind::Escort => "companion-hover-escort",
        };
        let args = Args::new()
            .name("name", name)
            .name("owner", &self.owner_name)
            .text("creature", creature.to_lowercase());
        lang.render(id, &args)
    }
}
