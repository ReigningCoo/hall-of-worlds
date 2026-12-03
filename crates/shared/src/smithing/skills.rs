//! Smithing's six sub-skills (owner, 2026-12-01): three general ones every
//! step draws on a mix of, and three product ones checked when a pattern is
//! used. The product ones kept their paths from before, so saved practice
//! stays on them.

/// Smithing itself.
pub const SMITHING: &str = "crafting/smithing";
/// Precision: placing blows, judging colour, fine work.
pub const PRECISION: &str = "crafting/smithing/precision";
/// Power: heavy blows, moving metal.
pub const POWER: &str = "crafting/smithing/power";
/// Endurance: long work, many folds, mail.
pub const ENDURANCE: &str = "crafting/smithing/endurance";
/// Weaponsmithing: blades, heads and hilts.
pub const WEAPONSMITHING: &str = "crafting/smithing/weapons";
/// Armoursmithing: plate, mail, scale and lamellar.
pub const ARMOURSMITHING: &str = "crafting/smithing/armour";
/// Blacksmithing: tools and hardware.
pub const BLACKSMITHING: &str = "crafting/smithing/tools";

/// The general sub-skills, in the skill tree's order.
pub const GENERAL: [&str; 3] = [PRECISION, POWER, ENDURANCE];

/// The product sub-skills, in the skill tree's order.
pub const PRODUCTS: [&str; 3] = [WEAPONSMITHING, ARMOURSMITHING, BLACKSMITHING];
