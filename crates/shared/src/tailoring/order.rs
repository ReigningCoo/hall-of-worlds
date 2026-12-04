//! What a tailor asks the server for (tailoring plan PR 5): a row of tools
//! working carried fibre, thread or cloth with no design (a process), or a
//! row making a design from carried cloth and thread (a making); at the
//! Spinning Wheel, Loom or Tailor's Table asked for, a town's virtual
//! workshop, or with what is carried; run `count` times. The panel (PR 6)
//! sends it as `ClientMessage::Tailor`.

use serde::{Deserialize, Serialize};

use super::{ClothAsk, Tool};
use crate::craft::Draft;
use crate::id::Id;

/// What the order does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TailorJob {
    /// A process (`Process`): the carried pieces of fibre, thread or cloth
    /// going in (all used up), combing rather than carding, the loom's
    /// options, carried bottles of Dye for a Vat step (so many from each
    /// stack, every one emptied) or a carried bottle of fresh water (given
    /// back empty).
    Process {
        inputs: Vec<Id>,
        combed: bool,
        cloth: ClothAsk,
        dyes: Vec<(Id, u32)>,
        water: Option<Id>,
    },
    /// A making from a design (`Making`): the carried pieces of cloth in its
    /// input boxes in order, the thread, bottles of Dye for a Vat step after
    /// (so many from each stack, every one emptied) or a potion bathed in
    /// last (given back empty).
    Make {
        draft: Draft,
        cloth: Vec<Id>,
        thread: Option<Id>,
        /// Fur leather for a fur lining and a Gold Ingot for gold thread
        /// (PR 3b), grams taken off.
        #[serde(default)]
        fur: Option<Id>,
        #[serde(default)]
        gold: Option<Id>,
        dyes: Vec<(Id, u32)>,
        potion: Option<Id>,
    },
}

/// One tailoring order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailoringOrder {
    /// The row's tools, in order.
    pub steps: Vec<Tool>,
    pub job: TailorJob,
    /// A cell of the Spinning Wheel, Loom or Tailor's Table to work at,
    /// which the player must face; `None` for a town's virtual workshop, or
    /// carried tools only.
    pub bench: Option<(i64, i64)>,
    /// How many runs (at least 1).
    pub count: u32,
}

impl TailoringOrder {
    /// Every carried item it names, in order.
    pub fn named(&self) -> Vec<Id> {
        match &self.job {
            TailorJob::Process {
                inputs,
                dyes,
                water,
                ..
            } => (inputs.iter().copied())
                .chain(dyes.iter().map(|&(id, _)| id))
                .chain(*water)
                .collect(),
            TailorJob::Make {
                cloth,
                thread,
                fur,
                gold,
                dyes,
                potion,
                ..
            } => (cloth
                .iter()
                .copied()
                .chain(*thread)
                .chain(*fur)
                .chain(*gold))
            .chain(dyes.iter().map(|&(id, _)| id))
            .chain(*potion)
            .collect(),
        }
    }
}
