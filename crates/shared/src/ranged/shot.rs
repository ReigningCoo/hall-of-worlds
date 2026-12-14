//! One shot or throw put together (ranged weapons plan PR 4): what flies
//! (the ammunition, or the thing thrown), how it leaves (`launch`), and what
//! it carries to whoever it meets (`combat::Shot`): its harm by its energy,
//! the weapon's quality, the ammunition's head and damage; its split; the
//! skill aiming it; a fire arrow's fire.

use super::{AmmoForm, Family, HeldLauncher, Launch, launch};
use crate::combat::{Shot, quality_factor};
use crate::durability::{SOFT, hardness};
use crate::skill::SkillId;

use super::FIRE_HARM;

/// How hard what strikes is (durability plan PR 3): a forged head iron, a
/// blunt one or none the shaft's or shot's own material.
fn head_hardness(ammo: &AmmoForm) -> u16 {
    match ammo.make.head {
        Some(head) if head != super::Head::Blunt => hardness(crate::material::Material::Iron),
        _ => ammo.material().map_or(SOFT, hardness),
    }
}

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
                hardness: head_hardness(ammo),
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
            hardness: crate::value::main_material(held.item).map_or(SOFT, hardness),
        },
        cap: None,
    })
}

/// `ammo` shot by a spring of `energy` millijoules on a device of
/// `quality` (an arrow trap, traps plan PR 8): no one's skill aims it.
pub fn sprung_shot(ammo: &AmmoForm, quality: crate::item::Quality, energy: u64) -> Loosed {
    let launch = Launch::of_energy(ammo.grams(), energy);
    let harm = launch.harm() * quality_factor(quality) / 1000 * ammo.harm_per_mille() / 1000;
    Loosed {
        launch,
        shot: Shot {
            harm,
            split: ammo.split(),
            skill: None,
            fire: if ammo.burns() { FIRE_HARM } else { 0 },
            hardness: head_hardness(ammo),
        },
        cap: ammo.range_cap(),
    }
}
