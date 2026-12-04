//! Jewellery's sub-skills, one per tool (jewellery plan, owner 2026-12-01),
//! under Crafting › Jewellery.

/// Jewellery itself: chance and the step limit will lean on it.
pub const JEWELLERY: &str = "crafting/jewellery";
/// Casting: the Crucible's (melting metal, casting bars, mounts and charms).
pub const CASTING: &str = "crafting/jewellery/casting";
/// Wiredrawing: the Draw Plate's (wire for chains, claws and bails).
pub const WIREDRAWING: &str = "crafting/jewellery/wiredrawing";
/// Forming: the Jeweller's Hammer's (bands sized on the mandrel, torcs).
pub const FORMING: &str = "crafting/jewellery/forming";
/// Linking: the Pliers' (chain links, twisting, jump rings).
pub const LINKING: &str = "crafting/jewellery/linking";
/// Soldering: the Blowpipe's (joins, settings, bails, stations).
pub const SOLDERING: &str = "crafting/jewellery/soldering";
/// Engraving: the Graver's (engraved surfaces, beast heads, stones' seats).
pub const ENGRAVING: &str = "crafting/jewellery/engraving";
/// Burnishing: the Burnisher's (setting gems, polishing).
pub const BURNISHING: &str = "crafting/jewellery/burnishing";
/// Gem Cutting: the Lapidary Wheel's Lap (rough gems into cut stones).
pub const GEM_CUTTING: &str = "crafting/jewellery/gemcutting";

/// Every sub-skill, in the skill tree's order (`Tool::ALL`'s).
pub const SUB_SKILLS: [&str; 8] = [
    CASTING,
    WIREDRAWING,
    FORMING,
    LINKING,
    SOLDERING,
    ENGRAVING,
    BURNISHING,
    GEM_CUTTING,
];
