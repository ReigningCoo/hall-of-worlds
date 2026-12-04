//! Which kinds are wares, their usual material, and the categories each may
//! be made in.

use crate::item::ItemKind;
use crate::material::{Category, Material};

use Category::{Bone, Ceramic, Glass, Metal, Wood};

impl ItemKind {
    /// What a ware is made of when nothing says otherwise: the glass
    /// apparatus glass, the Cupel earthenware, the smith's Crucible
    /// stoneware, the Mortar and Pestle bronze, the Bowl wood. None for any
    /// other kind (vessels' and bottles' are their forms').
    pub const fn usual_material(self) -> Option<Material> {
        Some(match self {
            Self::Retort | Self::Alembic | Self::Pelican => Material::Glass,
            Self::Cupel => Material::Earthenware,
            Self::SmithsCrucible => Material::Stoneware,
            Self::MortarAndPestle => Material::Bronze,
            Self::Bowl => Material::Wood,
            _ => return None,
        })
    }

    /// The categories a ware may be made in; none for any other kind.
    pub const fn ware_categories(self) -> &'static [Category] {
        match self {
            // Copper stills and earthenware alembics stood beside glass ones.
            Self::Retort | Self::Alembic => &[Glass, Ceramic, Metal],
            Self::Pelican => &[Glass],
            // Of bone ash or clay.
            Self::Cupel => &[Ceramic, Bone],
            Self::SmithsCrucible => &[Ceramic],
            Self::MortarAndPestle => &[Metal, Ceramic, Wood],
            Self::Bowl => &[Wood, Ceramic, Glass, Metal],
            _ => &[],
        }
    }

    /// Whether a ware of this kind may be made of `material`.
    pub fn ware_takes(self, material: Material) -> bool {
        self.ware_categories().contains(&material.category())
    }
}

/// Every material of `categories`, in `Material::ALL`'s order: what Give
/// Item offers.
pub fn materials_in(categories: &[Category]) -> Vec<Material> {
    (Material::ALL.into_iter())
        .filter(|material| categories.contains(&material.category()))
        .collect()
}

/// What a vessel may be made of: `vessel`'s materials, or any vessel's.
pub fn vessel_materials(vessel: Option<crate::vessel::VesselKind>) -> Vec<Material> {
    let kinds = match vessel {
        Some(vessel) => vec![vessel],
        None => crate::vessel::VesselKind::ALL.to_vec(),
    };
    (Material::ALL.into_iter())
        .filter(|material| kinds.iter().any(|kind| kind.takes(*material)))
        .collect()
}
