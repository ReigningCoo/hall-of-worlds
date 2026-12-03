//! Which tannage a hide comes out as, by exactly what went in with it, and
//! how long it soaks and how much of it is left (Claude's first guesses).

use super::{Agent, TanRefused};
use crate::livestock::Cure;
use crate::material::Material;

/// Game minutes in a game hour.
pub const HOUR_MINUTES: u64 = 60;

/// The tannage a hide cured as `cure` becomes with exactly the agents
/// `agents` (in any order, each once), Parchment rather than Rawhide when
/// `parchment` is asked: Tanbark Leather; Alum, Salt, Flour and Egg Suede;
/// a brain or oil Buff Leather; a pelt with Alum Fur; Ash Rawhide or
/// Parchment. Anything else is refused.
pub fn tannage(cure: Cure, agents: &[Agent], parchment: bool) -> Result<Material, TanRefused> {
    let mut agents = agents.to_vec();
    agents.sort();
    agents.dedup();
    use Agent::*;
    let made = match agents.as_slice() {
        [Tanbark] => Material::Leather,
        [Alum, Salt, Flour, Egg] => Material::Suede,
        [Brain] | [Oil] => Material::BuffLeather,
        [Alum] if cure == Cure::Pelt => Material::Fur,
        [Alum] => return Err(TanRefused::NotPelt),
        [Ash] if parchment => Material::Parchment,
        [Ash] => Material::Rawhide,
        _ => return Err(TanRefused::Mixture),
    };
    match parchment && made != Material::Parchment {
        true => Err(TanRefused::Mixture),
        false => Ok(made),
    }
}

/// How long a hide soaks into `tannage`, in game minutes: bark 3 days, alum
/// a day, brain or oil 12 hours, liming for rawhide or parchment 6.
pub fn wait_minutes(tannage: Material) -> u64 {
    let hours = match tannage {
        Material::Leather => 72,
        Material::Suede | Material::Fur => 24,
        Material::BuffLeather => 12,
        _ => 6,
    };
    hours * HOUR_MINUTES
}

/// How much of a raw hide's weight is left as `tannage`, in percent: fur
/// keeps its hair, parchment is scraped thin.
pub fn yield_percent(tannage: Material) -> u32 {
    match tannage {
        Material::Fur => 60,
        Material::Leather | Material::BuffLeather => 50,
        Material::Suede | Material::Rawhide => 45,
        _ => 30,
    }
}
