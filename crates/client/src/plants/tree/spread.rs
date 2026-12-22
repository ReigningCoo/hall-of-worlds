//! How wide a tree's trunk and crown stand over the ground, for the dark
//! patches under them.

use shared::fruit::Fruits;
use shared::tree::TreeStage;

use super::look::{stage_size, trunk_metres};
use super::{TreeModel, kind_look, tree_size};
use crate::plants::fruit::{fruit_trunk, sized_spread};
use crate::plants::plan::METRE;

/// The trunk's radius at its foot and the crown's reach of a tree drawn as
/// `model`, in world units; no crown (0) over a stump, `None` while cleared.
pub fn tree_spread(model: &TreeModel) -> Option<(f32, f32)> {
    match model {
        TreeModel::Wild(kind, stage, _) => {
            let (_, reach) = tree_size(*kind, *stage)?;
            let trunk = trunk_metres(&kind_look(*kind)) * METRE;
            Some(match stage {
                TreeStage::Stump => (trunk, 0.0),
                // As thick as it is drawn grown back so far (`Look::new`).
                _ => (trunk * stage_size(*stage).max(0.3), reach),
            })
        }
        TreeModel::Fruit(key, stage, _) => {
            let def = Fruits::built_in().get(key)?;
            match stage {
                TreeStage::Cleared => None,
                TreeStage::Stump => Some((fruit_trunk(def), 0.0)),
                _ => Some(sized_spread(def, stage_size(*stage))),
            }
        }
    }
}

#[cfg(test)]
mod tests;
