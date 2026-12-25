//! Who an ability chosen by hand is aimed at.

use shared::ability::Ability;
use shared::id::Id;

/// Who an ability chosen by hand is aimed at: `Some(None)` for the player
/// themselves, `None` if it can't be aimed. Kick at the target or a door; anything
/// else needs a target.
pub(super) fn aim(ability: Ability, target: Option<Id>) -> Option<Option<Id>> {
    match ability {
        // At the target, or with none (or none in reach: the server's to say)
        // the closed door beside the player.
        Ability::Kick => Some(target),
        // Asked for by their panels (`press_oil.rs`, `press_juice.rs`,
        // `ferment/`, `alchemy`, `cooking`; Woodwork's from woodwork plan
        // PR 4, Smith's from smithing plan PR 4, Leatherwork's from leatherwork plan
        // PR 6, Tailor's from tailoring plan PR 6, Jewellery's from jewellery plan PR 4),
        // never queued.
        Ability::PressOil
        | Ability::PressJuice
        | Ability::Alchemy
        | Ability::Ferment
        | Ability::Cook
        | Ability::Woodwork
        | Ability::Smith
        | Ability::Leatherwork
        | Ability::Tailor
        | Ability::Jewellery
        // Glassblowing's and Pottery's from glass and pottery plan PR 5.
        | Ability::Glassblowing
        | Ability::Pottery
        // Repair's from its panel (`repair`, durability plan PR 6).
        | Ability::Repair
        // Opens the design panel (magic plan PR 9), never sent.
        | Ability::Magic => None,
        // On no one: the water or tree faced, or the log chosen
        // (`ask_wanted`); Draw Weapon on the player's own belt.
        Ability::CollectWater
        | Ability::FellTree
        | Ability::CutKindling
        | Ability::MakeCampfire
        | Ability::DrawWeapon => Some(None),
        // Turned on and off, on the player (Search, from the menu of choices).
        ability if ability.is_toggle() => Some(None),
        _ => target.map(Some),
    }
}
