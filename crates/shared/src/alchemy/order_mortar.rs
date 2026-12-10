//! A Mortar as asked for, checked against what is carried: herbs (or fungi)
//! ground dry, with an oil or with pure alcohol; or dyestuffs ground with a
//! bottle of water into a Grind (tailoring plan PR 2).

use std::collections::BTreeMap;

use super::{OrderRefused, Solvent, Step};
use crate::brewing::{GroundHerb, HerbStack, Ingredient};
use crate::dyestuff::Dyeing;
use crate::fungus::Fungi;
use crate::herb::Herbs;
use crate::id::Id;
use crate::item::Inventory;
use crate::potion::Liquid;

impl Inventory {
    /// The Mortar step for the stacks `ids` and the solvent's bottle,
    /// counting what one run uses in `uses` and the herbs handled.
    pub(super) fn mortar_step<'a>(
        &self,
        (ids, solvent): (&[Id], Option<Id>),
        herbs: &'a Herbs,
        herb_stacks: &[HerbStack],
        uses: &mut BTreeMap<Id, u32>,
        handled: &mut Vec<String>,
    ) -> Result<Step<'a>, OrderRefused> {
        let mut grind_dirty = false;
        let solvent = match solvent {
            Some(id) => {
                *uses.entry(id).or_insert(0) += 1;
                match self.alchemy_liquid(id) {
                    Some(Liquid::Oil(oil)) => Some(Solvent::Oil(oil)),
                    Some(Liquid::Alcohol) => Some(Solvent::Alcohol),
                    // Water grinds dyestuffs: a Grind, for Dye.
                    Some(Liquid::Water(water)) => {
                        grind_dirty = water.is_dirty();
                        None
                    }
                    _ => return Err(OrderRefused::Solvent),
                }
            }
            None => Some(Solvent::Dry),
        };
        let Some(solvent) = solvent else {
            return self.grind_step(ids, uses, grind_dirty);
        };
        let mut ground = Vec::new();
        for id in ids {
            let stack = herb_stacks.iter().find(|stack| stack.stack == *id);
            let stack = stack.ok_or(OrderRefused::Herb)?;
            let unknown = OrderRefused::UnknownHerb;
            ground.push(match stack.ingredient {
                Ingredient::Herb => {
                    let def = herbs.get(&stack.herb).ok_or(unknown)?;
                    GroundHerb::herb(def, stack.quality)
                }
                Ingredient::Fungus => {
                    let def = Fungi::built_in().get(&stack.herb).ok_or(unknown)?;
                    GroundHerb::fungus(def)
                }
            });
            handled.push(stack.herb.clone());
            *uses.entry(*id).or_insert(0) += 1;
        }
        Ok(Step::Mortar {
            herbs: ground,
            solvent,
        })
    }

    /// Dyestuffs ground with water: each stack a dye source (`Dyeing::of`).
    fn grind_step<'a>(
        &self,
        ids: &[Id],
        uses: &mut BTreeMap<Id, u32>,
        dirty: bool,
    ) -> Result<Step<'a>, OrderRefused> {
        let mut dyes = Vec::new();
        for id in ids {
            let stack = self.alchemy_stack(*id).ok_or(OrderRefused::Dyestuff)?;
            dyes.push(Dyeing::of(stack.top()).ok_or(OrderRefused::Dyestuff)?);
            *uses.entry(*id).or_insert(0) += 1;
        }
        Ok(Step::Grind { dyes, dirty })
    }
}
