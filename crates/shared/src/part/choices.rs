//! What each option of a part can be (`item_form::choices`' arm for parts):
//! its kind's designs, any metal (a head's or prod's, those its weapon
//! takes), and any cask size for hoops.

use super::{HeadOf, PartDesign, designs, metals};
use crate::item::{ItemKind, Quality};
use crate::item_form::{Choices, RollRequest, choices};
use crate::material::{Category, Material};

/// The metals `weapon` can be made of, by its own choices.
pub(super) fn weapon_metals(weapon: ItemKind, quality: Quality) -> Vec<Material> {
    let weapon = choices(weapon, quality, &RollRequest::NONE);
    (weapon.materials.into_iter())
        .filter(|material| material.category() == Category::Metal)
        .collect()
}

/// A part's choices, given what else `request` asks.
pub fn part_choices(kind: ItemKind, quality: Quality, request: &RollRequest) -> Choices {
    let materials = match (kind, request.part) {
        (ItemKind::WeaponHead, Some(PartDesign::Weapon(head))) => {
            weapon_metals(head.kind(), quality)
        }
        (ItemKind::WeaponHead, _) => {
            let mut all: Vec<Material> = (HeadOf::ALL.into_iter())
                .flat_map(|head| weapon_metals(head.kind(), quality))
                .collect();
            all.sort();
            all.dedup();
            all
        }
        (ItemKind::CrossbowProd, _) => weapon_metals(ItemKind::Crossbow, quality),
        _ => metals(),
    };
    Choices {
        parts: designs(kind),
        materials,
        cask_sizes: match kind {
            ItemKind::CaskHoops => crate::cask::CaskSize::ALL.to_vec(),
            _ => Vec::new(),
        },
        ..Choices::default()
    }
}
