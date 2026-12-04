//! What each metal asks of a smith (owner, 2026-12-01): a Smithing level
//! worked out from its melting point and how well it works (first guesses),
//! and for the magical metals better tools and an always-lit forge.

use crate::item::Quality;
use crate::material::{Category, Material};

/// What working one metal needs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetalNeeds {
    /// The Smithing skill it asks, in percent: below it, the note and a lower
    /// chance (PR 2).
    pub skill: u8,
    /// The least quality every tool used on it must be, if any.
    pub tools: Option<Quality>,
    /// Whether only an always-lit forge is hot enough (adamantine's).
    pub always_lit: bool,
}

impl MetalNeeds {
    const fn skill(skill: u8) -> Self {
        Self {
            skill,
            tools: None,
            always_lit: false,
        }
    }
}

/// What working `metal` needs, or `None` for anything not a metal. Soft,
/// low-melting tin and lead ask nothing; copper a little; the precious
/// metals, zinc and brass more; bronze, iron and steel more again as they
/// melt hotter and work harder; mithril and adamantine most, with tools at
/// least Rare and Epic, adamantine only at an always-lit forge.
pub fn metal_needs(metal: Material) -> Option<MetalNeeds> {
    if metal.category() != Category::Metal {
        return None;
    }
    Some(match metal {
        Material::Tin | Material::Lead | Material::Pewter => MetalNeeds::skill(0),
        Material::Copper => MetalNeeds::skill(5),
        Material::Gold | Material::Silver => MetalNeeds::skill(10),
        Material::Zinc | Material::Brass => MetalNeeds::skill(15),
        Material::Bronze => MetalNeeds::skill(20),
        Material::Iron => MetalNeeds::skill(25),
        Material::Steel => MetalNeeds::skill(40),
        Material::Mithril => MetalNeeds {
            tools: Some(Quality::Rare),
            ..MetalNeeds::skill(70)
        },
        Material::Adamantine => MetalNeeds {
            tools: Some(Quality::Epic),
            always_lit: true,
            ..MetalNeeds::skill(90)
        },
        // A metal added later and not given its own yet: as iron.
        _ => MetalNeeds::skill(25),
    })
}
