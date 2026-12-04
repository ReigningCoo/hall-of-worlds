//! Pottery's sub-skills, one per tool (glass and pottery plan, owner
//! 2026-12-01), under Crafting › Pottery.

/// Pottery itself: chance and the step limit lean on it.
pub const POTTERY: &str = "crafting/pottery";
/// Wedging: the Wedging Wire's (the clay cut, slammed and tempered).
pub const WEDGING: &str = "crafting/pottery/wedging";
/// Throwing: the Potter's Wheel's own (the pot raised on the wheel).
pub const THROWING: &str = "crafting/pottery/throwing";
/// Turning: the Turning Tool's (a foot trimmed, a handle pulled, slip or
/// sgraffito).
pub const TURNING: &str = "crafting/pottery/turning";
/// Glazing: the Glaze Mop's (the glaze laid on).
pub const GLAZING: &str = "crafting/pottery/glazing";
/// Firing: the Kiln's own (drying, bisque and glaze firings).
pub const FIRING: &str = "crafting/pottery/firing";

/// Every sub-skill, in the skill tree's order (`Tool::ALL`'s).
pub const SUB_SKILLS: [&str; 5] = [WEDGING, THROWING, TURNING, GLAZING, FIRING];
