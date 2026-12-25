//! Making something from a design (tailoring plan PR 3): cloth cut out with
//! the Shears and sewn with the Needle and thread, then perhaps a heated
//! Vat dyeing it, or bathing it in a potion as its last step (a weak lasting
//! bonus, the crafting rules' quench).

use super::dye_bath::bath;
use super::{Product, TailorStep, Tool};
use crate::craft::{Draft, Quench};
use crate::creature::CreatureKind;
use crate::item::Item;
use crate::material::Material;
use crate::stock::Stock;

/// Everything about one making.
#[derive(Clone, Debug)]
pub struct Making<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [TailorStep],
    /// The pieces of cloth in the input boxes, all alike.
    pub cloth: &'a [&'a Item],
    /// Thread stock for the Needle.
    pub thread: Option<&'a Item>,
    /// Bottles of Dye for a Vat step.
    pub dyes: &'a [&'a Item],
    /// Fur leather for a design's fur lining (PR 3b).
    pub fur: Option<&'a Item>,
    /// A Gold Ingot for a design's gold thread (PR 3b).
    pub gold: Option<&'a Item>,
    /// A potion for a last Vat step.
    pub potion: Option<Quench>,
    /// The Vat is heated.
    pub heat: bool,
    /// At a bench (better work).
    pub bench: bool,
    /// Who works: what is worn is made to fit them, and weighed so, unless its
    /// size is asked.
    pub wearer: CreatureKind,
}

/// The most pieces of cloth one making takes.
pub const MOST_CLOTH: usize = 4;

/// Why a making can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeRefused {
    /// Tailoring doesn't make that kind (or that construction).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`).
    DraftUnfit,
    /// Its row lacks a tool it needs (the Shears and the Needle).
    MissingTool(Tool),
    /// A tool that belongs in a process (Cards, Spindle, Band Loom).
    NotInMaking(Tool),
    NoCloth,
    /// More pieces of cloth than `MOST_CLOTH`.
    TooManyPieces,
    /// The input box at this place holds something other than cloth.
    NotCloth(usize),
    /// The pieces of cloth aren't alike.
    MixedCloth,
    /// A narrow band for what needs wide cloth.
    NeedsWideCloth,
    /// The piece in the input box at this place is too small.
    TooLittle(usize),
    /// It can't be made of this cloth: its material, weave or pattern.
    WrongCloth,
    /// No thread, too little, or something else in its box.
    Thread,
    /// The Vat isn't heated.
    NoHeat,
    /// The Vat needs dye or a potion, not both; a bottle that isn't dye;
    /// dye or a potion with no Vat; a potion bath not the last step.
    Bath,
    TooLittleDye,
    /// Fur missing, too little, not Fur leather, or given where the design
    /// has no fur lining.
    Fur,
    /// Gold missing, too little, not a Gold Ingot, or given where the
    /// design has no gold thread.
    Gold,
}

impl Making<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// The cloth's material: the first piece's.
    pub fn material(&self) -> Option<Material> {
        Some(cloth_of(self.cloth.first()?)?.material)
    }

    /// Checks it, giving what it makes. Amounts are checked by `uses`.
    pub fn check(&self) -> Result<Product, MakeRefused> {
        let construction = self.draft.request.construction;
        let product = Product::of(self.draft.kind, construction).ok_or(MakeRefused::NotMade)?;
        if !self.draft.fits() {
            return Err(MakeRefused::DraftUnfit);
        }
        let tools = self.tools();
        for tool in [Tool::Shears, Tool::Needle] {
            if !tools.contains(&tool) {
                return Err(MakeRefused::MissingTool(tool));
            }
        }
        if let Some(&other) =
            (tools.iter()).find(|tool| !matches!(tool, Tool::Shears | Tool::Needle | Tool::Vat))
        {
            return Err(MakeRefused::NotInMaking(other));
        }
        self.check_cloth(&product)?;
        if !self
            .thread
            .and_then(Item::stock)
            .is_some_and(|form| form.stock == Stock::Thread)
        {
            return Err(MakeRefused::Thread);
        }
        self.check_vat(&tools)?;
        if self.fur.is_some_and(|item| !super::is_fur(item)) {
            return Err(MakeRefused::Fur);
        }
        if self.gold.is_some_and(|item| !super::is_gold(item)) {
            return Err(MakeRefused::Gold);
        }
        Ok(product)
    }

    fn check_cloth(&self, product: &Product) -> Result<(), MakeRefused> {
        let first = self.cloth.first().ok_or(MakeRefused::NoCloth)?;
        if self.cloth.len() > MOST_CLOTH {
            return Err(MakeRefused::TooManyPieces);
        }
        if let Some(wrong) = self.cloth.iter().position(|item| cloth_of(item).is_none()) {
            return Err(MakeRefused::NotCloth(wrong));
        }
        let key = |item: &Item| {
            let mut form = item.stock().cloned();
            if let Some(form) = &mut form {
                form.grams = 0;
            }
            form
        };
        if self.cloth.iter().any(|item| key(item) != key(first)) {
            return Err(MakeRefused::MixedCloth);
        }
        let narrow = (cloth_of(first).and_then(|form| form.textile.as_ref()))
            .is_some_and(|textile| textile.narrow);
        if narrow && !product.narrow {
            return Err(MakeRefused::NeedsWideCloth);
        }
        Ok(())
    }

    fn check_vat(&self, tools: &[Tool]) -> Result<(), MakeRefused> {
        let vats = tools.iter().filter(|&&tool| tool == Tool::Vat).count();
        let dyed = !self.dyes.is_empty();
        let bathed = self.potion.is_some();
        match vats {
            0 if !dyed && !bathed => return Ok(()),
            1 if dyed != bathed => {}
            _ => return Err(MakeRefused::Bath),
        }
        if !self.heat {
            return Err(MakeRefused::NoHeat);
        }
        if dyed && bath(self.dyes).is_none() {
            return Err(MakeRefused::Bath);
        }
        let last = tools.last() == Some(&Tool::Vat);
        let potion = matches!(self.potion, Some(Quench::Potion(_)));
        if bathed && (!last || !potion) {
            return Err(MakeRefused::Bath);
        }
        Ok(())
    }
}

/// A piece of cloth stock's form, if it is one.
pub fn cloth_of(item: &Item) -> Option<&crate::stock::StockForm> {
    item.stock().filter(|form| form.stock == Stock::Cloth)
}
