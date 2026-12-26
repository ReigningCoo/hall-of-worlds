//! Durability (durability plan, owner 2026-12-03; `docs/context/design/items.md`):
//! how good an item is now compared with perfect, as a `Condition` with a
//! ceiling. Wear (direct damage) lowers the condition and can be repaired up
//! to the ceiling; decay (time) lowers both and is never undone.
//!
//! PR 1 of 7 is the core: the condition on every item, the rules by kind
//! (`rules`), the effectiveness curve, stacks averaging, and value. PR 2 is
//! decay: its clock (`clock.rs`), what slows or stops it (`preserve.rs`,
//! salting in `salt.rs`), spoiling (`spoiled.rs`), and what it does to food
//! and materials (`fresh.rs`). PR 3 is combat wear: when two things meet
//! (`wear.rs`, `shield_wear.rs`), wearing an item down (`worn_down.rs`).
//! PR 4 is other wear: tools by use (`tool_wear.rs`), footwear by the ground
//! walked (`walk_wear.rs`), clothes and bags by playtime (`time_wear.rs`),
//! wear owed until a whole hundredth (`owed.rs`), and worn bags slowing
//! moves (`bag_wear.rs`). PR 5 is repair (`repair.rs`): tools by what an item
//! is made of, how much comes back by sub-skill, crafting tools cleaned.

mod acid;
mod bag_wear;
mod clock;
mod combat_wear;
mod condition;
mod effect;
mod fresh;
mod hardness;
mod owed;
mod pouch;
mod preserve;
mod repair;
mod rot_off;
mod rules;
mod salt;
mod shield_wear;
mod spoil;
mod spoiled;
mod time_wear;
mod tool_wear;
mod walk_wear;
mod wear;
mod wears;
mod worn_down;

pub use acid::{Acid, OOZE_ACID, SLIME_ACID, touching};
pub use bag_wear::{MOST_SLOWED, slowed_percent};
pub use clock::{Decay, Decayed};
pub use combat_wear::Striking;
pub use condition::{Condition, FULL};
pub use effect::effectiveness;
pub use fresh::{as_material, freshen, freshened, material_steps};
pub use hardness::{SOFT, hardness, toughness};
pub use owed::{WearOwed, Worn};
pub use pouch::{herb_pouch_times, kept_times};
pub use preserve::{Life, PRESERVED_TIMES, is_hide, lifetime, maturing, saltable};
pub use repair::{
    CLEAN_SECONDS, Method, Need, REPAIR_SECONDS, REPAIR_SECONDS_FULL, RepairAt, RepairMaterial,
    RepairPlace, RepairPlan, RepairRefused, RepairTool, Repairable, Repaired, ToolNeed,
    apply_repair, can_repair_carried, choose_repair, find_repairable, helps_repair, material_grams,
    method, needs_repair, plan_repair, repair_seconds, repair_words, repairable, repaired_to,
};
pub use rot_off::Rotted;
pub use rules::{Rules, WearRule, rules};
pub use salt::{SaltRefused, salt_needed};
pub use shield_wear::{construction_wear, rim_wear, shield_wear};
pub use spoil::{DecayRule, Spoils, decay_rule};
pub use spoiled::{SpoiledForm, spoil};
pub use time_wear::{TIME_WEAR, time_wear};
pub use tool_wear::{TOOL_WEAR, best_tool};
pub use walk_wear::{FOOTWEAR_WEAR, Ground, WORLD_MAP_CELLS, footwear_wear};
pub use wear::{
    ARMOUR_WEAR_PER_HEALTH, BLOW_WEAR, SHIELD_WEAR_PER_HEALTH, armour_wear, blow_wear, met_wear,
};
pub use wears::{Wears, wears};
pub use worn_down::LOOT_LEAST;

#[cfg(test)]
mod other_wear_tests;
#[cfg(test)]
mod wear_tests;

#[cfg(test)]
mod decay_tests;
#[cfg(test)]
mod pouch_tests;
#[cfg(test)]
mod tests;
