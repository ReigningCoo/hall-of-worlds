//! Abilities that need a tool carried: without it they can't be used, and the
//! client greys them out like anything else that can't be used now.

use super::Ability;
use crate::item::{Inventory, ItemKind};

impl Ability {
    /// The tool it needs carried, if any: anywhere in what is carried, bags too.
    pub const fn tool(self) -> Option<ItemKind> {
        match self {
            Self::PressOil | Self::PressJuice => Some(ItemKind::OilPress),
            Self::MakeCampfire => Some(ItemKind::Kindling),
            _ => None,
        }
    }

    /// Whether `carried` has its tool, or it needs none. Collect Water needs an
    /// empty bottle to fill, or a cask with room for water (`shared::cask`);
    /// Fell Tree and Cut Kindling a one-handed axe held, not just carried
    /// (`shared::woodcutting`); Ranged Attack a ranged weapon or throwing blade
    /// held, with ammunition for it carried if it shoots; Bash a shield held,
    /// not slung; Draw Weapon a weapon sheathed or one held with an empty
    /// holder hung for it (`Inventory::may_draw`).
    pub fn has_tool(self, carried: &Inventory) -> bool {
        match self {
            Self::CollectWater => {
                return carried.empty_bottle().is_some() || carried.cask_for_water();
            }
            Self::FellTree | Self::CutKindling => return carried.held_axe().is_some(),
            Self::Bash => return carried.held_shield().is_some(),
            // Something sheathed to draw, or held to put back.
            Self::DrawWeapon => return carried.may_draw(),
            // A ranged weapon or throwing blade held, with something to
            // shoot if it shoots.
            Self::RangedAttack => {
                return carried
                    .held_launcher()
                    .is_some_and(|held| match held.ranged() {
                        Some(form) if held.shoots() => {
                            crate::ranged::ammo_to_use(carried, form).is_some()
                        }
                        _ => true,
                    });
            }
            // Any apparatus carried (`alchemy::Apparatus::item`).
            Self::Alchemy => {
                let apparatus = crate::alchemy::Apparatus::ALL.into_iter();
                let mut kinds = apparatus.filter_map(|apparatus| apparatus.item());
                return kinds.any(|kind| carried.count_of(kind) > 0);
            }
            // A usable yeast carried; the cask may lie in reach.
            Self::Ferment => return !carried.ferment_choices().yeasts.is_empty(),
            _ => {}
        }
        self.tool().is_none_or(|kind| carried.count_of(kind) > 0)
    }
}
