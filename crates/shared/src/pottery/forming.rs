//! Forming something from a draft (owner): one row of steps in order, the
//! Wedging Wire (the clay with its temper, Sand or Grog), the Potter's
//! Wheel's own wheel and the Turning Tool, from a lump of clay stock, into a
//! Greenware work piece the Kiln fires (`Firing`). Only at a Potter's Wheel
//! (or a town's): Throwing is done nowhere else (owner).

use super::{Product, Tool};
use crate::craft::Draft;
use crate::item::{Item, Quality};
use crate::material::{Category, Material};
use crate::stock::Stock;

/// One step: its tool and that tool's quality (none for a bench's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PotStep {
    pub tool: Tool,
    pub quality: Option<Quality>,
}

/// What clay is tempered with, wedged in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Temper {
    /// Sand items (`glass::SAND_GRAMS` each).
    Sand,
    /// Grog items, crushed fired pottery (`clay::GROG_GRAMS` each): the only
    /// temper for refractory wares.
    Grog,
}

/// Everything about one forming.
#[derive(Clone, Copy, Debug)]
pub struct Forming<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [PotStep],
    /// The lump of clay stock it is thrown from.
    pub clay: &'a Item,
    /// Sand items to temper it with.
    pub sand: u32,
    /// Grog items to temper it with.
    pub grog: u32,
    /// At a Potter's Wheel, or a town's.
    pub wheel: bool,
}

/// Why a forming can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormRefused {
    /// Fired clay doesn't make that (yet).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// The draft asks for a material that isn't fired clay.
    NotCeramic,
    /// Throwing is done only at a Potter's Wheel (owner).
    NoWheel,
    /// Its steps aren't in the tools' order (Wedging Wire, wheel, Turning
    /// Tool), are there twice, or include a firing's.
    Order,
    /// Its row lacks a tool it needs.
    MissingTool(Tool),
    /// What it is thrown from isn't clay stock, or not of the body the draft
    /// asks for.
    WrongClay,
    /// Both Sand and Grog: one temper at a time.
    TwoTempers,
    /// Tempered without the Wedging Wire, or Sand in a refractory ware.
    WrongTemper,
    /// A refractory ware's clay must be tempered with Grog.
    NeedsGrog,
    /// Less temper than the clay takes (`clay_use`).
    TooLittleTemper,
    /// The clay is too little for it (`clay_use`).
    TooLittle,
}

impl Forming<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// Whether it was wedged.
    pub fn wedged(&self) -> bool {
        self.tools().contains(&Tool::WedgingWire)
    }

    /// Its temper, if any (`TwoTempers` aside).
    pub fn temper(&self) -> Option<Temper> {
        match (self.sand, self.grog) {
            (0, 0) => None,
            (_, 0) => Some(Temper::Sand),
            _ => Some(Temper::Grog),
        }
    }

    /// The clay's body, if it is clay stock.
    pub fn body(&self) -> Option<Material> {
        (self.clay.stock())
            .filter(|stock| stock.stock == Stock::Clay)
            .map(|stock| stock.material)
    }

    /// The tools a product needs in its row: the wheel, the Turning Tool for
    /// what is turned.
    pub fn needs(&self, product: &Product) -> Vec<Tool> {
        let mut tools = vec![Tool::Wheel];
        if product.turned {
            tools.push(Tool::TurningTool);
        }
        tools
    }

    /// Checks it, giving what it makes.
    pub fn check(&self) -> Result<&'static Product, FormRefused> {
        let product = Product::of(self.draft).ok_or(FormRefused::NotMade)?;
        if !self.draft.fits() {
            return Err(FormRefused::DraftUnfit);
        }
        let asked = self.draft.request.material;
        if asked.is_some_and(|it| it.category() != Category::Ceramic) {
            return Err(FormRefused::NotCeramic);
        }
        if !self.wheel {
            return Err(FormRefused::NoWheel);
        }
        let tools = self.tools();
        let in_order = tools.windows(2).all(|pair| pair[0] < pair[1]);
        if !in_order || tools.iter().any(|tool| !tool.forms()) {
            return Err(FormRefused::Order);
        }
        if let Some(&missing) = self.needs(product).iter().find(|it| !tools.contains(it)) {
            return Err(FormRefused::MissingTool(missing));
        }
        let body = self.body().ok_or(FormRefused::WrongClay)?;
        if asked.is_some_and(|it| it != body) {
            return Err(FormRefused::WrongClay);
        }
        if self.sand > 0 && self.grog > 0 {
            return Err(FormRefused::TwoTempers);
        }
        if self.temper().is_some() && !self.wedged() {
            return Err(FormRefused::WrongTemper);
        }
        if product.refractory {
            match self.temper() {
                Some(Temper::Grog) => {}
                Some(Temper::Sand) => return Err(FormRefused::WrongTemper),
                None => return Err(FormRefused::NeedsGrog),
            }
        }
        Ok(product)
    }
}
