//! `Brains`: one network per category, read from a RON file each (built in,
//! `data/`). A category with no net (or one made for other inputs) has the
//! hand-written scores choose for it.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

use super::super::colony::colony_net_fits;
use super::super::think::Category;
use super::Net;

/// One category's weights file: no net until trained.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BrainFile {
    pub net: Option<Net>,
}

/// Every category's brain, where it has one.
#[derive(Clone, Debug, Default)]
pub(crate) struct Brains {
    pub prey: Option<Net>,
    pub predator: Option<Net>,
    pub warband: Option<Net>,
    pub caster: Option<Net>,
    pub hive: Option<Net>,
    /// The colony's own net, weighing a hive's goal (`colony`), of its own
    /// smaller shape.
    pub colony: Option<Net>,
}

static BUILT_IN: LazyLock<Brains> = LazyLock::new(|| Brains {
    prey: read("prey", include_str!("data/prey.ron")),
    predator: read("predator", include_str!("data/predator.ron")),
    warband: read("warband", include_str!("data/warband.ron")),
    caster: read("caster", include_str!("data/caster.ron")),
    hive: read("hive", include_str!("data/hive.ron")),
    colony: read_colony(include_str!("data/colony.ron")),
});

impl Brains {
    /// The brains the game is built with.
    pub(crate) fn built_in() -> &'static Self {
        &BUILT_IN
    }

    /// The net `category` thinks with, if it has one.
    pub(crate) fn of(&self, category: Category) -> Option<&Net> {
        match category {
            Category::Prey => self.prey.as_ref(),
            Category::Predator => self.predator.as_ref(),
            Category::Warband => self.warband.as_ref(),
            Category::Caster => self.caster.as_ref(),
            Category::Hive => self.hive.as_ref(),
        }
    }
}

/// The net in the weights file `text` for `name`, if it holds one that fits
/// today's inputs and outputs: otherwise none, with a warning.
pub(crate) fn read(name: &str, text: &str) -> Option<Net> {
    read_shaped(name, text, Net::fits)
}

/// The colony net in the weights file `text`, if it holds one of its shape.
pub(crate) fn read_colony(text: &str) -> Option<Net> {
    read_shaped("colony", text, colony_net_fits)
}

fn read_shaped(name: &str, text: &str, fits: fn(&Net) -> bool) -> Option<Net> {
    let file: BrainFile = match ron::from_str(text) {
        Ok(file) => file,
        Err(error) => {
            bevy::log::warn!("the {name} brain's weights can't be read: {error}");
            return None;
        }
    };
    let net = file.net?;
    if !fits(&net) {
        bevy::log::warn!("the {name} brain's weights were made for other inputs: not used");
        return None;
    }
    Some(net)
}
