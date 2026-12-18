//! Every item a craft's order names, for a hireling's stand-ins
//! (`stand_in::NamesItems`, companions' home plan PR 12a).

use super::stand_in::NamesItems;
use crate::alchemy::{AlchemyOrder, OrderStep};
use crate::glassblowing::{GlassJob, GlassblowingOrder};
use crate::id::Id;
use crate::jewellery::JewelleryOrder;
use crate::leatherwork::{LeatherJob, LeatherworkOrder};
use crate::pottery::{PotJob, PotteryOrder};
use crate::smithing::{SmithWork, SmithingOrder};
use crate::tailoring::{TailorJob, TailoringOrder};
use crate::woodwork::{WoodworkOrder, Work};

impl NamesItems for WoodworkOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.work {
            Work::Process { input, .. } => vec![input],
            Work::Make {
                parts,
                metal,
                finish,
                ..
            } => (parts.iter_mut().chain(metal.iter_mut()))
                .chain(finish.as_mut())
                .collect(),
        }
    }
}

impl NamesItems for SmithingOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.work {
            SmithWork::Shape { ingot, .. } => vec![ingot],
            SmithWork::Finish {
                piece,
                quench,
                copy,
                hilt,
                ..
            } => [Some(piece), quench.as_mut(), copy.as_mut()]
                .into_iter()
                .flatten()
                .chain(hilt.wood.as_mut())
                .chain(hilt.leather.as_mut())
                .chain(hilt.rivets.as_mut())
                .collect(),
            SmithWork::Weld { a, b, .. } => vec![a, b],
            SmithWork::Alloy { a, b, kindling } => [Some(a), b.as_mut(), kindling.as_mut()]
                .into_iter()
                .flatten()
                .collect(),
        }
    }
}

impl NamesItems for LeatherworkOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.job {
            LeatherJob::Tan { hide, agents, .. } => {
                std::iter::once(hide).chain(agents.iter_mut()).collect()
            }
            LeatherJob::Make {
                leather,
                thread,
                metal,
                water,
                finish,
                ..
            } => (leather.iter_mut())
                .chain(thread.as_mut())
                .chain(metal.iter_mut())
                .chain(water.as_mut())
                .chain(finish.as_mut())
                .collect(),
        }
    }
}

impl NamesItems for TailoringOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.job {
            TailorJob::Process {
                inputs,
                dyes,
                water,
                ..
            } => (inputs.iter_mut())
                .chain(dyes.iter_mut().map(|(id, _)| id))
                .chain(water.as_mut())
                .collect(),
            TailorJob::Make {
                cloth,
                thread,
                fur,
                gold,
                dyes,
                potion,
                ..
            } => (cloth.iter_mut())
                .chain(thread.as_mut())
                .chain(fur.as_mut())
                .chain(gold.as_mut())
                .chain(dyes.iter_mut().map(|(id, _)| id))
                .chain(potion.as_mut())
                .collect(),
        }
    }
}

impl NamesItems for JewelleryOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        let mut ids: Vec<&mut Id> = (self.top.iter_mut().chain(&mut self.bottom)).collect();
        ids.extend(&mut self.gems);
        ids.extend(self.abrasive.iter_mut().chain(&mut self.potion));
        ids
    }
}

impl NamesItems for GlassblowingOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.job {
            GlassJob::Melt {
                flux,
                cullet,
                colourant,
                ..
            } => {
                let mut ids: Vec<&mut Id> = flux.iter_mut().collect();
                ids.extend(cullet);
                ids.extend(colourant);
                ids
            }
            GlassJob::Blow { glass, .. } => vec![glass],
        }
    }
}

impl NamesItems for PotteryOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        match &mut self.job {
            PotJob::Form { clay, .. } => vec![clay],
            PotJob::Fire {
                greenware,
                glaze,
                colourant,
            } => {
                let mut ids = vec![greenware];
                ids.extend(glaze.iter_mut().chain(colourant));
                ids
            }
        }
    }
}

impl NamesItems for AlchemyOrder {
    fn names_mut(&mut self) -> Vec<&mut Id> {
        let mut ids: Vec<&mut Id> = self.source.iter_mut().collect();
        for step in &mut self.steps {
            match step {
                OrderStep::Mortar { herbs, solvent } => {
                    ids.extend(herbs);
                    ids.extend(solvent);
                }
                OrderStep::Retort { liquids, solid } => {
                    ids.extend(liquids);
                    ids.extend(solid);
                }
                OrderStep::Alembic { alcohol } => ids.extend(alcohol),
                OrderStep::Filter { powder } => ids.extend(powder),
                OrderStep::Cupel | OrderStep::Pelican => {}
            }
        }
        ids
    }
}
