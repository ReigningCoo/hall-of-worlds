//! Crafting: making things, building included. A first draft, for the owner to change.

use crate::sheet::Attribute::{Agility, Intellect, Perception, Strength, Toughness};

use super::super::draft::{Draft, branch, leaf};

pub(in super::super) const CRAFTING: Draft = branch(
    "crafting",
    "Crafting",
    &[Agility, Intellect],
    &[
        leaf("building", "Building", &[Strength, Intellect]),
        branch(
            "smithing",
            "Smithing",
            &[Strength, Agility],
            // Three general sub-skills every step draws a mix of, and three
            // product ones checked when a pattern is used (smithing plan,
            // owner, 2026-12-01): `smithing::Step`. The product ones kept
            // their paths, so practice saved on them stays.
            &[
                leaf("precision", "Precision", &[Perception]),
                leaf("power", "Power", &[Strength]),
                leaf("endurance", "Endurance", &[Toughness]),
                leaf("weapons", "Weaponsmithing", &[]),
                leaf("armour", "Armoursmithing", &[]),
                leaf("tools", "Blacksmithing", &[]),
            ],
        ),
        // Sub-skills by step (leatherwork plan, owner, 2026-12-01): the
        // Tannery's `tanning::TANNING`, then one per tool of the
        // Leatherworker's Bench (`leatherwork::Tool`). Leatherwork itself
        // kept its path, so practice saved on it stays.
        branch(
            "leatherwork",
            "Leatherwork",
            &[],
            &[
                leaf("tanning", "Tanning", &[]),
                leaf("clicking", "Clicking", &[]),
                leaf("stitching", "Stitching", &[]),
                leaf("moulding", "Moulding", &[]),
                leaf("tooling", "Tooling", &[]),
            ],
        ),
        // One sub-skill per tool (tailoring plan, owner, 2026-12-01):
        // `tailoring::Tool`. Tailoring itself kept its path, so practice
        // saved on it stays.
        branch(
            "tailoring",
            "Tailoring",
            &[Agility],
            &[
                leaf("carding", "Carding", &[]),
                leaf("spinning", "Spinning", &[]),
                leaf("weaving", "Weaving", &[]),
                leaf("dyeing", "Dyeing", &[]),
                leaf("cutting", "Cutting Out", &[]),
                leaf("sewing", "Sewing", &[]),
            ],
        ),
        // One sub-skill per tool (woodwork plan, owner, 2026-12-01):
        // `woodwork::Tool`. Woodwork itself kept its path, so practice saved
        // on it stays.
        branch(
            "woodwork",
            "Woodwork",
            &[],
            &[
                leaf("sawing", "Sawing", &[]),
                leaf("hewing", "Hewing", &[]),
                leaf("riving", "Riving", &[]),
                leaf("shaving", "Shaving", &[]),
                leaf("carving", "Carving", &[]),
                leaf("turning", "Turning", &[]),
                leaf("joinery", "Joinery", &[]),
            ],
        ),
        // One sub-skill per tool (cooking plan, owner, 2026-11-20):
        // `cooking::Tool`.
        branch(
            "cooking",
            "Cooking",
            &[Perception],
            &[
                leaf("cutting", "Cutting", &[]),
                leaf("frying", "Frying", &[]),
                leaf("boiling", "Boiling", &[]),
                leaf("mixing", "Mixing", &[]),
                leaf("baking", "Baking", &[]),
                leaf("straining", "Straining", &[]),
                leaf("pounding", "Pounding", &[]),
            ],
        ),
        // One sub-skill per apparatus (Alchemy plan, owner, 2026-11-19), each
        // learned on first picking its apparatus up: `alchemy::Apparatus`.
        branch(
            "alchemy",
            "Alchemy",
            &[Intellect],
            &[
                leaf("grinding", "Grinding", &[]),
                leaf("infusing", "Infusing", &[]),
                leaf("distilling", "Distilling", &[]),
                leaf("calcining", "Calcining", &[]),
                leaf("filtering", "Filtering", &[]),
                leaf("circulating", "Circulating", &[]),
            ],
        ),
        // One sub-skill per tool (jewellery plan, owner, 2026-12-01):
        // `jewellery::Tool`, each learned on first carrying it.
        branch(
            "jewellery",
            "Jewellery",
            &[Agility, Perception],
            &[
                leaf("casting", "Casting", &[]),
                leaf("wiredrawing", "Wiredrawing", &[]),
                leaf("forming", "Forming", &[]),
                leaf("linking", "Linking", &[]),
                leaf("soldering", "Soldering", &[]),
                leaf("engraving", "Engraving", &[]),
                leaf("burnishing", "Burnishing", &[]),
                leaf("gemcutting", "Gem Cutting", &[]),
            ],
        ),
        // One sub-skill per tool (glass and pottery plan, owner, 2026-12-01):
        // `glassblowing::Tool`, the lehr's (a Glass Furnace's own) Annealing.
        branch(
            "glassblowing",
            "Glassblowing",
            &[Agility, Toughness],
            &[
                leaf("melting", "Melting", &[]),
                leaf("blowing", "Blowing", &[]),
                leaf("shaping", "Shaping", &[]),
                leaf("finishing", "Finishing", &[]),
                leaf("annealing", "Annealing", &[]),
            ],
        ),
        // One sub-skill per tool (glass and pottery plan, owner, 2026-12-01):
        // `pottery::Tool`, the Potter's Wheel's own Throwing and the Kiln's
        // own Firing.
        branch(
            "pottery",
            "Pottery",
            &[Agility, Perception],
            &[
                leaf("wedging", "Wedging", &[]),
                leaf("throwing", "Throwing", &[]),
                leaf("turning", "Turning", &[]),
                leaf("glazing", "Glazing", &[]),
                leaf("firing", "Firing", &[]),
            ],
        ),
        // Keeping yeast and fermenting drinks (drinks plan).
        leaf("fermenting", "Fermenting", &[Perception]),
    ],
);
