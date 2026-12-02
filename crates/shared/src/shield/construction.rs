//! `Construction`: how a shield's face is made, which sets how heavy it is
//! for its size and what it may be made of, faced with and rimmed with.

use serde::{Deserialize, Serialize};

use super::{Facing, Rim};
use crate::material::Material as M;

/// How a shield's face is made (the research's constructions).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Construction {
    /// Soft wood planks butted edge to edge (the Viking round shield).
    Planks,
    /// Thin layers of wood glued crosswise (scutum, kite, pavise).
    Laminated,
    /// Carved from one piece of wood (klebit, salawaku), or of horn (madu).
    Carved,
    /// A wicker frame covered in hide (pelta, chīmalli).
    Wicker,
    /// Coiled or woven rattan or cane (tengpai, peurise awe).
    Rattan,
    /// One pounded rawhide on a staff (isihlangu).
    Rawhide,
    /// Layers of hide sewn and glued (adarga, dhal).
    LayeredHide,
    /// Thick board under leather (targe).
    LeatherOverWood,
    /// Wood under a thin metal skin (aspis).
    MetalOverWood,
    /// All metal (rotella, steel bucklers).
    Metal,
    /// A thin hammered sheet of bronze or brass (Yetholm, peurise teumaga).
    Sheet,
}

impl Construction {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Planks => "Planks",
            Self::Laminated => "Laminated",
            Self::Carved => "Carved",
            Self::Wicker => "Wicker",
            Self::Rattan => "Rattan",
            Self::Rawhide => "Rawhide on a staff",
            Self::LayeredHide => "Layered hide",
            Self::LeatherOverWood => "Leather over wood",
            Self::MetalOverWood => "Metal over wood",
            Self::Metal => "Metal",
            Self::Sheet => "Sheet metal",
        }
    }

    /// How thick its main material is, in tenths of a mm: with the material's
    /// density this gives its weight a square metre before facing (the
    /// research's 4 to 22 kg a m², checked against museum pieces).
    pub const fn thickness(self) -> u32 {
        match self {
            Self::Planks => 80,
            Self::Laminated => 120,
            Self::Carved => 150,
            Self::Wicker => 25,
            Self::Rattan => 100,
            Self::Rawhide => 30,
            Self::LayeredHide => 60,
            Self::LeatherOverWood => 180,
            Self::MetalOverWood => 150,
            Self::Metal => 18,
            Self::Sheet => 6,
        }
    }

    /// The tallest it is made, in cm: an all-metal shield goes only to 65
    /// (the research's never-made list).
    pub const fn most_cm(self) -> u16 {
        match self {
            Self::Metal => 65,
            Self::Sheet => 75,
            _ => u16::MAX,
        }
    }

    /// What its main part may be made of, by how often: a design's own list
    /// only picks among these.
    pub const fn mains(self) -> &'static [(M, u64)] {
        match self {
            Self::Planks | Self::Laminated => &[
                (M::Linden, 30),
                (M::Fir, 20),
                (M::Poplar, 15),
                (M::Alder, 15),
                (M::Spruce, 10),
                (M::Willow, 10),
            ],
            Self::Carved => &[
                (M::Poplar, 25),
                (M::Willow, 20),
                (M::Ash, 20),
                (M::Oak, 15),
                (M::Ebony, 10),
            ],
            Self::Wicker => &[(M::Willow, 70), (M::Hazel, 30)],
            Self::Rattan => &[(M::Rattan, 80), (M::Bamboo, 20)],
            Self::Rawhide => &[(M::Rawhide, 1)],
            Self::LayeredHide => &[(M::Rawhide, 70), (M::HardenedLeather, 30)],
            Self::LeatherOverWood => &[(M::Linden, 50), (M::Fir, 30), (M::Poplar, 20)],
            Self::MetalOverWood => &[
                (M::Poplar, 30),
                (M::Linden, 30),
                (M::Willow, 20),
                (M::Alder, 20),
            ],
            Self::Metal => &[
                (M::Steel, 55),
                (M::Iron, 30),
                (M::Bronze, 10),
                (M::Brass, 5),
            ],
            Self::Sheet => &[(M::Bronze, 70), (M::Brass, 30)],
        }
    }

    /// Whether its main part can be made of this: wood (or horn, carved),
    /// rattan or cane, hide, or metal, by construction.
    pub fn takes(self, material: M) -> bool {
        use crate::material::Category;
        let category = material.category();
        match self {
            Self::Carved => matches!(category, Category::Wood | Category::Bone),
            Self::Rattan => category == Category::Plant,
            Self::Rawhide | Self::LayeredHide => category == Category::Leather,
            Self::Metal | Self::Sheet => category == Category::Metal,
            _ => category == Category::Wood,
        }
    }

    /// Whether a spiked boss can be fixed to it: not to rattan or hide (the
    /// research's never-made list).
    pub const fn takes_spike(self) -> bool {
        !matches!(self, Self::Rattan | Self::Rawhide | Self::LayeredHide)
    }

    /// What its face may be covered with, by how often.
    pub const fn facings(self) -> &'static [(Facing, u64)] {
        use Facing as F;
        match self {
            Self::Planks => &[
                (F::None, 30),
                (F::Leather, 30),
                (F::Rawhide, 20),
                (F::Canvas, 20),
            ],
            Self::Laminated => &[
                (F::Leather, 40),
                (F::Rawhide, 20),
                (F::Canvas, 15),
                (F::Parchment, 15),
                (F::Gesso, 10),
            ],
            Self::Wicker => &[(F::Rawhide, 60), (F::Leather, 30), (F::Feathers, 10)],
            Self::Rattan => &[(F::None, 80), (F::Canvas, 20)],
            Self::LeatherOverWood => &[(F::Leather, 70), (F::Rawhide, 30)],
            Self::MetalOverWood => &[(F::Bronze, 1)],
            Self::Carved | Self::Rawhide | Self::LayeredHide | Self::Metal | Self::Sheet => {
                &[(F::None, 1)]
            }
        }
    }

    /// What its edge may be bound with, by how often.
    pub const fn rims(self) -> &'static [(Rim, u64)] {
        use Rim as R;
        match self {
            Self::Planks => &[
                (R::None, 20),
                (R::Rawhide, 40),
                (R::Leather, 20),
                (R::Iron, 20),
            ],
            Self::Laminated => &[(R::Rawhide, 40), (R::Leather, 30), (R::Iron, 30)],
            Self::Carved => &[(R::None, 70), (R::Rattan, 30)],
            Self::Wicker => &[(R::None, 50), (R::Rawhide, 50)],
            Self::Rattan => &[(R::Rattan, 1)],
            Self::LayeredHide => &[(R::None, 50), (R::Rawhide, 50)],
            Self::LeatherOverWood => &[(R::Leather, 60), (R::Iron, 20), (R::None, 20)],
            Self::MetalOverWood => &[(R::Bronze, 70), (R::Iron, 30)],
            Self::Rawhide | Self::Metal | Self::Sheet => &[(R::None, 1)],
        }
    }
}
