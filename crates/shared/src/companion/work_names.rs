//! Every item a craft's order names, for a hireling's stand-ins
//! (`stand_in::NamesItems`, companions' home plan PR 12a).

use super::stand_in::NamesItems;
use crate::id::Id;
use crate::leatherwork::{LeatherJob, LeatherworkOrder};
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
