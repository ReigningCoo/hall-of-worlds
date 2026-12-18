//! Rolling a new vessel, as Give Item and shops make them.

use super::{VesselForm, VesselKind};
use crate::item_form::{Field, Refused, RollRequest};
use crate::juice::juice_fruit;
use crate::material::Material;
use crate::potion::{Liquid, LiquidKind};
use crate::rng::{Rng, Seed};
use crate::site::BuildingKind;
use crate::stock::{Stock, shop_material};

/// The vessel a `RollRequest` asks for: which one (`vessel`) rolled unless
/// asked (among those that may be of the material asked for), of its usual
/// material unless asked (`material`), empty unless asked for a water, an
/// oil, a juice or a cordial (then full, the fruit rolled). Refused for a
/// potion (`Field::Liquid`): potions stay in bottles; and for a material the
/// vessel can't be made of (`Field::Material`).
pub fn vessel_to(rng: &mut Rng, request: &RollRequest) -> Result<VesselForm, Refused> {
    let may_be = |vessel: VesselKind| request.material.is_none_or(|it| vessel.takes(it));
    let vessel = match request.vessel {
        Some(vessel) => vessel,
        None => {
            let options: Vec<_> = VesselKind::ALL
                .into_iter()
                .filter(|it| may_be(*it))
                .collect();
            if options.is_empty() {
                return Err(Refused(Field::Material));
            }
            options[rng.range_u64(0, options.len() as u64) as usize]
        }
    };
    if !may_be(vessel) {
        return Err(Refused(Field::Material));
    }
    let mut empty = VesselForm::new(vessel);
    if let Some(material) = request.material {
        empty = empty.made_of(material);
    }
    match request.liquid {
        None => Ok(empty),
        Some(LiquidKind::Water(water)) => Ok(empty.full_of(Liquid::Water(water))),
        Some(LiquidKind::Oil(oil)) => Ok(empty.full_of(Liquid::Oil(oil))),
        Some(LiquidKind::Juice) => Ok(empty.full_of(Liquid::Juice(juice_fruit(rng)))),
        Some(LiquidKind::Cordial) => Ok(empty.full_of(Liquid::Cordial(juice_fruit(rng)))),
        Some(LiquidKind::Drink) => Ok(empty.full_of(crate::fermentation::rolled_drink(rng))),
        Some(LiquidKind::Vinegar) => Ok(empty.full_of(crate::fermentation::rolled_vinegar(rng))),
        Some(LiquidKind::Alcohol) => Ok(empty.full_of(Liquid::Alcohol)),
        Some(LiquidKind::Milk) => Ok(empty.full_of(crate::farmyard::rolled_milk(rng))),
        Some(LiquidKind::Honey) => Ok(empty.full_of(crate::farmyard::rolled_honey(rng))),
        Some(LiquidKind::SoySauce) => Ok(empty.full_of(Liquid::SoySauce)),
        Some(LiquidKind::Dye) => Ok(empty.full_of(crate::dye::rolled_dye(rng))),
        Some(LiquidKind::Potion | LiquidKind::Ink) => Err(Refused(Field::Liquid)),
    }
}

/// The vessels a shop makes (`shop::stock_request`): carpenters' wooden
/// tankards and cups, leatherworkers' leather ones and horns, jewellers'
/// pewter goblets, herbalists' wine bottles and jugs, potters' earthenware
/// cups, jugs, tankards and flasks, and glassworks' glass cups, goblets,
/// wine bottles, jugs and flasks (glass and pottery plan PR 1, their
/// material `vessel_material_for_shop`).
pub fn vessel_for_shop(shop: BuildingKind) -> &'static [VesselKind] {
    use VesselKind::*;
    match shop {
        BuildingKind::Carpenter => &[Tankard, Cup],
        BuildingKind::Leatherworker => &[Flask, Waterskin, DrinkingHorn],
        BuildingKind::Jeweller => &[Goblet],
        BuildingKind::Herbalist => &[WineBottle, Jug],
        BuildingKind::Potter => &[Cup, Jug, Tankard, Flask],
        BuildingKind::Glassworks => &[Cup, Goblet, WineBottle, Jug, Flask],
        _ => &[],
    }
}

/// What a shop's vessels are made of, rolled from `seed` (none: the kind's
/// usual one): carpenters' of a plank wood, potters' of a clay body (mostly
/// earthenware), glassworks' glass.
pub fn vessel_material_for_shop(shop: BuildingKind, seed: Seed) -> Option<Material> {
    match shop {
        BuildingKind::Carpenter => Some(shop_material(Stock::Plank, seed)),
        BuildingKind::Potter => Some(shop_material(Stock::Clay, seed)),
        BuildingKind::Glassworks => Some(Material::Glass),
        _ => None,
    }
}
