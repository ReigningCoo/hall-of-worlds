//! Making something from a draft (woodwork plan PR 2): the order both sides
//! check, a row of tool steps (one row, as Alchemy's), the blanks in its
//! input boxes, a finish of oil or a potion last, and where it is made.
//! The Lathe works only at a Workbench; bending and toasting only at a fire.

use super::{Blank, Product, Tool, check_metal, head_allowed};
use crate::cask::Toast;
use crate::craft::{Draft, Quench};
use crate::creature::CreatureKind;
use crate::item::{Item, ItemKind, Quality};
use crate::trap::{TrapCraft, craft_makes};

/// Where the work is done.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// At a Workbench (its own Lathe; better work, Legendary possible).
    pub workbench: bool,
    /// At a lit fire: a campfire, hearth or fireplace (the Mallet's
    /// bending, hardening and toasting).
    pub fire: bool,
}

/// One step: its tool and that tool's quality (none for the Lathe, the
/// Workbench's own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WoodStep {
    pub tool: Tool,
    pub quality: Option<Quality>,
}

/// Everything about one making.
#[derive(Clone, Debug)]
pub struct Making<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [WoodStep],
    /// The pieces of wood stock in the input boxes, in order.
    pub parts: &'a [&'a Item],
    /// Smithing's parts in the boxes after the wood (PR 10): the product's
    /// own in order, then any extras.
    pub metal: &'a [&'a Item],
    /// The last step's finish: oil or a potion.
    pub finish: Option<Quench>,
    /// How far a cask's inside is toasted (only a cask, at a fire).
    pub toast: Toast,
    pub place: Place,
    /// Today's game day, for green wood (`seasoning`).
    pub today: u64,
    /// Who works: what is worn is made to fit them, and weighed so, unless its
    /// size is asked.
    pub wearer: CreatureKind,
}

/// Why a making can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeRefused {
    /// Woodwork doesn't make that kind (yet).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// The Lathe works only at a Workbench (owner).
    LatheAwayFromBench,
    /// Its row lacks a tool it needs.
    MissingTool(Tool),
    /// It is bent, or toasted, and there's no fire.
    NeedsFire,
    /// Not as many input boxes filled as it takes.
    PartCount,
    /// The input box at this place holds something other than its blank.
    WrongPart(usize),
    /// The piece in the input box at this place is too small.
    TooLittle(usize),
    /// A head Woodwork can't make of wood (metal ones come as arrowheads
    /// or bolt heads).
    Head,
    /// Fewer metal parts than it takes, or too few in a count.
    MetalCount,
    /// The metal part at this place (among the metal boxes) isn't one it
    /// takes there, is there twice, or doesn't suit the plan.
    WrongMetal(usize),
    /// Toasting asked of something other than a cask.
    Toast,
    /// A finish of water or brine: only oil or a potion.
    Finish,
}

impl Making<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// Checks it, giving what it makes.
    pub fn check(&self) -> Result<&'static Product, MakeRefused> {
        let product = Product::for_making(self.draft.kind, !self.metal.is_empty())
            .ok_or(MakeRefused::NotMade)?;
        if !self.draft.fits() {
            return Err(MakeRefused::DraftUnfit);
        }
        let tools = self.tools();
        if tools.contains(&Tool::Lathe) && !self.place.workbench {
            return Err(MakeRefused::LatheAwayFromBench);
        }
        if let Some(&missing) = product.tools.iter().find(|tool| !tools.contains(tool)) {
            return Err(MakeRefused::MissingTool(missing));
        }
        let toasted = self.toast != Toast::Untoasted;
        if toasted && product.kind != ItemKind::Cask {
            return Err(MakeRefused::Toast);
        }
        if (product.bends || toasted) && !self.place.fire {
            return Err(MakeRefused::NeedsFire);
        }
        if self.parts.len() != product.parts.len() {
            return Err(MakeRefused::PartCount);
        }
        let blank = |part: &Item| part.wood_cut().map(|cut| cut.blank);
        if let Some(wrong) = (self.parts.iter().zip(product.parts))
            .position(|(part, &wanted)| blank(part) != Some(wanted))
        {
            return Err(MakeRefused::WrongPart(wrong));
        }
        if !craft_makes(
            self.draft.kind,
            self.draft.request.trap,
            TrapCraft::Woodwork,
        ) {
            return Err(MakeRefused::NotMade);
        }
        if self.metal.is_empty() && !head_allowed(self.draft) {
            return Err(MakeRefused::Head);
        }
        check_metal(product, self.draft, self.metal)?;
        if matches!(self.finish, Some(Quench::Water | Quench::Brine)) {
            return Err(MakeRefused::Finish);
        }
        Ok(product)
    }

    /// Whether any of its parts is still green.
    pub fn green(&self) -> bool {
        self.parts.iter().any(|part| part.is_green_wood(self.today))
    }

    /// Whether all its parts are riven.
    pub fn riven(&self) -> bool {
        (self.parts.iter()).all(|part| part.wood_cut().is_some_and(|cut| cut.blank.riven()))
    }

    /// Whether the Mallet's step is at a fire.
    pub fn at_fire_with_mallet(&self) -> bool {
        self.place.fire && self.tools().contains(&Tool::Mallet)
    }
}

/// The blanks a product's parts take, for the panel's input boxes.
pub fn parts_of(kind: ItemKind) -> &'static [Blank] {
    Product::of(kind).map_or(&[], |product| product.parts)
}
