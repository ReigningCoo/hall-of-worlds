//! Glassblowing's sub-skills, one per tool (glass and pottery plan, owner
//! 2026-12-01), under Crafting › Glassblowing.

/// Glassblowing itself: chance and the step limit lean on it.
pub const GLASSBLOWING: &str = "crafting/glassblowing";
/// Melting: the Glass Pot's (the batch melted into glass).
pub const MELTING: &str = "crafting/glassblowing/melting";
/// Blowing: the Blowing Iron's (gathering and blowing the bubble).
pub const BLOWING: &str = "crafting/glassblowing/blowing";
/// Shaping: the Jacks' (necks, bowls and bodies).
pub const SHAPING: &str = "crafting/glassblowing/shaping";
/// Finishing: the Pontil's (rims, handles, feet and arms).
pub const FINISHING: &str = "crafting/glassblowing/finishing";
/// Annealing: the Glass Furnace's own lehr (cooling slowly).
pub const ANNEALING: &str = "crafting/glassblowing/annealing";

/// Every sub-skill, in the skill tree's order (`Tool::ALL`'s).
pub const SUB_SKILLS: [&str; 5] = [MELTING, BLOWING, SHAPING, FINISHING, ANNEALING];
