//! Who a named mob is and what it does (inn folk plan PR 2): the inn's
//! staff, "Mara Tull, cook". Sent with its look (`EntityLook::title`) and
//! worded by the client in the player's language.

use serde::{Deserialize, Serialize};

use crate::lang::{Args, Lang, RenderError};
use crate::story::Person;

/// A named mob's name and occupation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobTitle {
    pub person: Person,
    pub occupation: Occupation,
}

/// What a named mob does, worded by `occupation-<key>` (`talk.ftl`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Occupation {
    Cook,
    Barkeep,
    Waiter,
}

impl Occupation {
    pub const ALL: [Self; 3] = [Self::Cook, Self::Barkeep, Self::Waiter];

    /// Its message's id.
    pub fn message(self) -> &'static str {
        match self {
            Self::Cook => "occupation-cook",
            Self::Barkeep => "occupation-barkeep",
            Self::Waiter => "occupation-waiter",
        }
    }
}

impl MobTitle {
    /// "Mara Tull, cook".
    pub fn text(&self, lang: &Lang) -> Result<String, RenderError> {
        let name = self.person.full_name(lang)?;
        let occupation = lang.render(self.occupation.message(), &Args::new())?;
        let args = Args::new()
            .name("name", &name)
            .text("occupation", occupation);
        lang.render("giver-title", &args)
    }
}
