//! One shot or throw put together (ranged weapons plan PR 4): what flies
//! (the ammunition, or the thing thrown), how it leaves (`launch`), and what
//! it carries to whoever it meets (`combat::Shot`): its harm by its energy,
//! the weapon's quality, the ammunition's head and damage; its split; the
//! skill aiming it; a fire arrow's fire.

use super::{AmmoForm, Family, HeldLauncher, Launch, launch};
use crate::combat::{Shot, quality_factor};
use crate::skill::SkillId;

use super::FIRE_HARM;

/// What leaves: how, and what it carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Loosed {
    pub launch: Launch,
    pub shot: Shot,
    /// The furthest it flies whatever sent it (a flu-flu's), in units.
    pub cap: Option<u64>,
}

/// `held` shooting `ammo` (or throwing itself, with none), by someone of
/// `strength`. `None` when it shoots ammunition and has none. A net or a
/// lasso harms nobody: it catches (PR 7, `Entangler`).
pub fn loose(held: &HeldLauncher, ammo: Option<&AmmoForm>, strength: u16) -> Option<Loosed> {
    let skill: Option<SkillId> = held.skill();
    let quality = quality_factor(held.quality());
    if held.shoots() {
        let ammo = ammo?;
        let launch = launch(held, strength, ammo.grams());
        let harm = launch.harm() * quality / 1000 * ammo.harm_per_mille() / 1000;
        let fire = if ammo.burns() { FIRE_HARM } else { 0 };
        return Some(Loosed {
            launch,
            shot: Shot {
                harm,
                split: ammo.split(),
                skill,
                fire,
            },
            cap: ammo.range_cap(),
        });
    }
    let split = held.launcher.thrown_split()?;
    let launch = launch(held, strength, held.item.total_weight());
    let catches = matches!(held.family(), Family::Net | Family::Lasso);
    Some(Loosed {
        launch,
        shot: Shot {
            harm: if catches {
                0
            } else {
                launch.harm() * quality / 1000
            },
            split,
            skill,
            fire: 0,
        },
        cap: None,
    })
}
