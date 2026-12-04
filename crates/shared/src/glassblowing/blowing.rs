//! Blowing something from a draft (owner): one row of steps in order, the
//! Blowing Iron (free, or into a mould), the Jacks, the Pontil, then the
//! Glass Furnace's lehr, from a piece of glass stock. Only at a lit Glass
//! Furnace (or a town's). Leaving the lehr out lowers chance and quality
//! rather than making anything wait (owner).

use super::{Product, Tool};
use crate::craft::Draft;
use crate::glass::GlassColour;
use crate::item::{Item, Quality};
use crate::material::Category;
use crate::stock::Stock;

/// One step: its tool and that tool's quality (none for the lehr, the
/// furnace's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlassStep {
    pub tool: Tool,
    pub quality: Option<Quality>,
}

/// Everything about one blowing.
#[derive(Clone, Copy, Debug)]
pub struct Blowing<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [GlassStep],
    /// The piece of glass stock gathered from.
    pub glass: &'a Item,
    /// Blown into a mould: no Jacks needed, but plainer (`MOULD_STEPS`).
    pub mould: bool,
    /// At a lit Glass Furnace, or a town's.
    pub furnace: bool,
}

/// Why a blowing can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlowRefused {
    /// Glass doesn't make that (yet).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// The draft asks for another material than glass.
    NotGlass,
    /// Nothing hot is done away from a lit Glass Furnace (owner).
    NoFurnace,
    /// Its steps aren't in the tools' order (Blowing Iron, Jacks, Pontil,
    /// lehr), are there twice, or include the Glass Pot.
    Order,
    /// Its row lacks a tool it needs.
    MissingTool(Tool),
    /// What it is blown from isn't glass stock of a known colour.
    WrongGlass,
    /// The glass is too little for it (`glass_use`).
    TooLittle,
}

impl Blowing<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// Whether it goes through the lehr.
    pub fn annealed(&self) -> bool {
        self.tools().contains(&Tool::Lehr)
    }

    /// The glass's colour, if it is glass.
    pub fn colour(&self) -> Option<GlassColour> {
        (self.glass.stock())
            .filter(|stock| stock.stock == Stock::Glass)
            .and_then(|stock| stock.glass_colour())
    }

    /// The tools a product needs in its row: the Blowing Iron, the Jacks
    /// unless blown into a mould, the Pontil for what is finished on it.
    pub fn needs(&self, product: &Product) -> Vec<Tool> {
        let mut tools = vec![Tool::BlowingIron];
        if !self.mould {
            tools.push(Tool::Jacks);
        }
        if product.pontil {
            tools.push(Tool::Pontil);
        }
        tools
    }

    /// Checks it, giving what it makes.
    pub fn check(&self) -> Result<&'static Product, BlowRefused> {
        let product = Product::of(self.draft).ok_or(BlowRefused::NotMade)?;
        if !self.draft.fits() {
            return Err(BlowRefused::DraftUnfit);
        }
        if (self.draft.request.material).is_some_and(|it| it.category() != Category::Glass) {
            return Err(BlowRefused::NotGlass);
        }
        if !self.furnace {
            return Err(BlowRefused::NoFurnace);
        }
        let tools = self.tools();
        let in_order = tools.windows(2).all(|pair| pair[0] < pair[1]);
        if !in_order || tools.contains(&Tool::GlassPot) {
            return Err(BlowRefused::Order);
        }
        if let Some(&missing) = self.needs(product).iter().find(|it| !tools.contains(it)) {
            return Err(BlowRefused::MissingTool(missing));
        }
        if self.colour().is_none() {
            return Err(BlowRefused::WrongGlass);
        }
        Ok(product)
    }
}
