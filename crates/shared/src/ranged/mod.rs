//! Ranged weapons shot or thrown by muscle alone (ranged weapons plan PR 1):
//! bows, crossbows, slings, darts, throwing clubs, boomerangs, bolas, nets,
//! lassos, blowguns and spear-throwers. A form is rolled once from a design's
//! row and kept. Thrown blades stay blades (`thrown_blade`). Their ammunition,
//! what each shoots and reloading (PR 2): `Ammo`, `AmmoForm`, `reload_ms`.
//! Shooting (PR 4): what is held (`HeldLauncher`), timing (`shot_timing`),
//! what leaves (`loose`, `launch`), accuracy (`spread`, `deviate`), flight
//! (`Flight`) and breaking (`after_stop`). Whether a shot would reach (PR 6):
//! `shot_range`, `clear_shot`. Boomerangs coming back, lines and entangling
//! (PR 7): `returns`, `line_units`, `Flight::returning`, `Entangler`, `Tangle`.
//! See `docs/context/shared/ranged.md`.

mod accuracy;
mod ammo;
mod ammo_form;
mod back;
mod breaking;
mod design;
mod entangle;
mod family;
mod flight;
mod form;
mod head;
mod held;
mod parts;
mod pierce;
mod power;
mod range;
mod reload;
mod roll;
mod shot;
mod skill;
mod split;
mod strength;
mod table;
mod takes;
mod timing;

pub use accuracy::{base_spread, deviate, spread};
pub use ammo::{Ammo, SHEAF};
pub use ammo_form::{
    AmmoForm, AmmoMake, DAMAGED_ACCURACY_PERCENT, DAMAGED_HARM_PERCENT, roll_ammo, shafts,
};
pub use back::{
    AKLYS_LINE_MM, CATCH_LIMITS, CATCH_PER_MILLE, HARPOON_LINE_MM, NET_LINE_MM,
    PULL_UNITS_PER_SECOND, RETURN_SPEED_PERCENT, catch_per_mille, line_units, returns,
};
pub use breaking::{Stop, after_stop};
pub use design::Design;
pub use entangle::{
    CUT_PERCENT, Entangler, HOLD_MS, LASSO_MS, NET_MS, SLOW_PERCENT, SLOW_SECONDS, TANGLE_STEP_MS,
    TRIP_SECONDS, Tangle, bolas, hold, hold_ms, ms_ticks,
};
pub use family::Family;
pub use flight::{Ending, FLU_FLU_UNITS, Flight};
pub use form::RangedForm;
pub use head::Head;
pub use held::{HeldLauncher, Launcher};
pub use parts::{Construction, Profile, Spanning};
pub use pierce::{PIERCED_PERCENT, PIERCED_SECONDS, pierced, pierces_shields};
pub use power::{Launch, MAX_FLIGHT_UNITS, launch};
pub use range::{clear_shot, shot_range};
pub use reload::{PACK_TIMES, SPANNING_TOOLS, fetch_ms, reload_ms, span_ms, tied_tools};
pub use roll::{roll_design, roll_ranged};
pub use shot::{Loosed, loose, sprung_shot};
pub use skill::{thrown_blade, thrown_blunt};
pub use split::FIRE_HARM;
pub use strength::STRENGTH_METAL_PERCENT;
pub use takes::{AmmoFrom, ammo_to_use};
pub use timing::{
    AIM_MS, AIM_SKILL_SAVING_MS, LOOSE_MS, ShotTiming, aim_ms, draw_ms, ms_energy, shot_timing,
};

/// Every design, in the order they are rolled from.
pub fn designs() -> impl Iterator<Item = Design> {
    table::rows().map(|row| row.design)
}

/// Every material a family's main parts may be made of, for Give Item.
pub fn main_materials(family: Family) -> Vec<crate::material::Material> {
    let mut materials: Vec<_> = table::rows()
        .filter(|row| row.family == family && row.weight > 0)
        .flat_map(|row| row.mains.iter().map(|&(material, _)| material))
        .collect();
    materials.sort();
    materials.dedup();
    materials
}

#[cfg(test)]
mod ammo_tests;
#[cfg(test)]
mod back_tests;
#[cfg(test)]
mod reload_tests;
#[cfg(test)]
mod shoot_tests;
#[cfg(test)]
mod tests;
