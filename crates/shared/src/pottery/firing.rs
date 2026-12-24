//! Firing a Greenware pot (owner): the Kiln dries and bisque-fires it, then
//! perhaps the Glaze Mop lays a glaze on and the Kiln fires it again; salt is
//! thrown into the second firing instead, with no mop. Drying is part of the
//! first firing, never a waiting item (owner). Only at a lit Kiln (or a
//! town's).

use super::{Glazing, PotStep, Product, Tool};
use crate::craft::{Draft, WorkForm};
use crate::item::Item;
use crate::material::Material;

/// Everything about one firing.
#[derive(Clone, Copy, Debug)]
pub struct Firing<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [PotStep],
    /// The Greenware pot fired.
    pub greenware: &'a Item,
    /// The glaze's box: a Glaze pot, Ash or Salt.
    pub glaze: Option<&'a Item>,
    /// The colourant's box: a Copper Oxide, for a green lead glaze.
    pub colourant: Option<&'a Item>,
    /// At a lit Kiln, or a town's.
    pub kiln: bool,
}

/// Why a firing can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FireRefused {
    /// Fired clay doesn't make that (yet).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// What is fired isn't a Greenware pot.
    NotGreenware,
    /// The Greenware was formed to be something else, or another vessel or
    /// size.
    OtherKind,
    /// Nothing is fired away from a lit Kiln (owner).
    NoKiln,
    /// Its steps aren't the Kiln, or the Kiln, the Glaze Mop and the Kiln
    /// (the Kiln twice for salt), or a forming's are among them.
    Order,
    /// Its row lacks a tool it needs: the mop or the second firing.
    MissingTool(Tool),
    /// A glazing step, or a second firing, with nothing to glaze with.
    NoGlaze,
    /// The glaze's or colourant's box holds something else.
    WrongGlaze,
    /// The glaze doesn't fire on the clay's body (celadon and salt need
    /// stoneware or porcelain).
    Unsuited,
    /// A refractory ware is never glazed.
    Refractory,
    /// Less glaze or colourant than the pot takes (`fire_use`).
    TooLittleGlaze,
}

impl Firing<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// The Greenware's form, if it is Greenware.
    pub fn work(&self) -> Option<&WorkForm> {
        self.greenware.work().filter(|work| work.is_greenware())
    }

    /// The clay's body, if it is Greenware.
    pub fn body(&self) -> Option<Material> {
        self.work().map(|work| work.material)
    }

    /// Its glaze, if it has a known one.
    pub fn glazing(&self) -> Option<Glazing> {
        self.glaze
            .and_then(|glaze| Glazing::of(glaze, self.colourant))
    }

    /// The steps a glazing (or none) takes, in order.
    pub fn route(glazing: Option<Glazing>) -> &'static [Tool] {
        match glazing {
            None => &[Tool::Kiln],
            Some(Glazing::Salt) => &[Tool::Kiln, Tool::Kiln],
            Some(_) => &[Tool::Kiln, Tool::GlazeMop, Tool::Kiln],
        }
    }

    /// Checks it, giving what it makes.
    pub fn check(&self) -> Result<&'static Product, FireRefused> {
        let product = Product::of(self.draft).ok_or(FireRefused::NotMade)?;
        let work = self.work().ok_or(FireRefused::NotGreenware)?;
        // First, as another's form given this pot's vessel and size may not fit.
        if work.becomes != self.draft.kind {
            return Err(FireRefused::OtherKind);
        }
        if !self.draft.fits() {
            return Err(FireRefused::DraftUnfit);
        }
        if (work.pot).is_some_and(|pot| pot.fired_as(self.draft).is_none()) {
            return Err(FireRefused::OtherKind);
        }
        if !self.kiln {
            return Err(FireRefused::NoKiln);
        }
        let tools = self.tools();
        if tools.first() != Some(&Tool::Kiln) || tools.iter().any(|tool| tool.forms()) {
            return Err(FireRefused::Order);
        }
        let glazing = match self.glaze {
            None if self.colourant.is_some() => return Err(FireRefused::WrongGlaze),
            None if tools.len() > 1 => return Err(FireRefused::NoGlaze),
            None => None,
            Some(_) => Some(self.glazing().ok_or(FireRefused::WrongGlaze)?),
        };
        if let Some(glazing) = glazing {
            if product.refractory {
                return Err(FireRefused::Refractory);
            }
            if !glazing.suits(work.material) {
                return Err(FireRefused::Unsuited);
            }
        }
        let route = Self::route(glazing);
        if tools != route {
            let missing = route
                .iter()
                .enumerate()
                .find(|&(at, tool)| tools.get(at) != Some(tool));
            return match missing {
                Some((_, &tool)) if tools.len() < route.len() => {
                    Err(FireRefused::MissingTool(tool))
                }
                _ => Err(FireRefused::Order),
            };
        }
        Ok(product)
    }
}
