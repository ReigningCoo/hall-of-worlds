//! What town shops keep of each stock (owner: shops first): the commoner
//! metals, tannages, fibres and woods, the commonest most often. No precious
//! or magical metals: those are for other ways in, later.

use super::Stock;
use crate::material::Material::{self, *};
use crate::rng::Seed;

/// The ingots a jeweller keeps (jewellery plan PR 1): silver and gold only,
/// silver more often.
const JEWELLERS_INGOTS: [(Material, u64); 2] = [(Silver, 70), (Gold, 30)];

/// The metal of an ingot new in a jeweller's shop, rolled from `seed`.
pub fn jewellers_ingot(seed: Seed) -> Material {
    seed.derive("shop stock")
        .rng()
        .pick_weighted(&JEWELLERS_INGOTS)
}

/// The material of a piece of `stock` new in a shop, rolled from `seed`.
pub fn shop_material(stock: Stock, seed: Seed) -> Material {
    seed.derive("shop stock").rng().pick_weighted(kept(stock))
}

/// What shops keep of `stock`, with how often each comes up.
pub(super) fn kept(stock: Stock) -> &'static [(Material, u64)] {
    match stock {
        Stock::Ingot => &[
            (Iron, 30),
            (Steel, 20),
            (Copper, 15),
            (Bronze, 15),
            (Brass, 10),
            (Lead, 10),
            (Tin, 5),
            (Zinc, 5),
        ],
        Stock::Leather => &[
            (Leather, 50),
            (Suede, 15),
            (Rawhide, 15),
            (BuffLeather, 10),
            (Fur, 10),
            (Parchment, 5),
        ],
        Stock::Cloth => &[
            (Wool, 35),
            (Linen, 30),
            (Hemp, 10),
            (Cotton, 10),
            (Silk, 5),
            (Felt, 5),
            (Ramie, 3),
            (Haircloth, 2),
        ],
        // Raw fibre by its thread (`fibre::Fibre::often` picks which).
        Stock::Fibre => &[
            (Wool, 40),
            (Linen, 30),
            (Hemp, 10),
            (Cotton, 10),
            (Silk, 5),
            (Ramie, 3),
            (Haircloth, 3),
        ],
        Stock::Thread => &[
            (Wool, 35),
            (Linen, 35),
            (Hemp, 10),
            (Cotton, 10),
            (Silk, 5),
            (Ramie, 3),
            (Haircloth, 2),
        ],
        // Gem cutters' abrasives: emery far more often than diamond dust.
        Stock::Abrasive => &[(Emery, 80), (DiamondDust, 20)],
        // Glass is all one material (its colour by `stock::glass_colour`);
        // potters' clay mostly earthenware.
        Stock::Glass => &[(Glass, 1)],
        Stock::Clay => &[(Earthenware, 70), (Stoneware, 25), (Porcelain, 5)],
        // Never sold: only taken from dragons (Give Item makes them).
        Stock::DragonScales => &[(DragonScale, 1)],
        Stock::Plank => &[
            (Oak, 20),
            (Pine, 20),
            (Ash, 10),
            (Beech, 10),
            (Elm, 8),
            (Spruce, 8),
            (Fir, 8),
            (Birch, 6),
            (Chestnut, 5),
            (Maple, 5),
            (Walnut, 3),
            (Yew, 2),
        ],
    }
}
