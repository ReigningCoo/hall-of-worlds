//! Making something from a draft (leatherwork plan PR 4): the order both
//! sides check, a row of tool steps (one row, as Woodwork's), the leather
//! stock in its input boxes, what its Awl step takes (thread or sinew,
//! buckles and rivets), hot water at the Last to harden it, and a finish
//! of oil or a potion with the Stamps.

use super::{Product, Tool, draft_allowed};
use crate::butchery::Piece;
use crate::craft::{Draft, Quench};
use crate::creature::CreatureKind;
use crate::item::{Item, ItemKind, Quality};
use crate::material::Material;
use crate::stock::Stock;

/// The sinew's key among animals' other parts (`livestock::Parts`).
pub const SINEW: &str = "sinew";

/// One step: its tool and that tool's quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeatherStep {
    pub tool: Tool,
    pub quality: Option<Quality>,
}

/// Everything about one making.
#[derive(Clone, Debug)]
pub struct Making<'a> {
    pub draft: &'a Draft,
    pub steps: &'a [LeatherStep],
    /// The pieces of leather stock in the input boxes, all one leather.
    pub leather: &'a [&'a Item],
    /// Thread stock or a sinew, for what is sewn.
    pub thread: Option<&'a Item>,
    /// Smithing's buckles and rivets.
    pub metal: &'a [&'a Item],
    /// A bottle of water with the Last: hot water hardening it.
    pub water: bool,
    /// The Stamps' finish: oil or a potion.
    pub finish: Option<Quench>,
    /// At a Leatherworker's Bench (better work).
    pub bench: bool,
    /// Who works: what is worn is made to fit them, and weighed so, unless its
    /// size is asked.
    pub wearer: CreatureKind,
}

/// Why a making can't go ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MakeRefused {
    /// Leatherwork doesn't make that kind (or that construction).
    NotMade,
    /// The draft asks for what can't be (`craft::Draft::fits`), or a vessel
    /// other than a waterskin.
    DraftUnfit,
    /// Its row lacks a tool it needs.
    MissingTool(Tool),
    /// No leather in the input boxes.
    NoLeather,
    /// The input box at this place holds something other than leather stock.
    NotLeather(usize),
    /// The pieces are of different leathers.
    MixedLeather,
    /// The piece in the input box at this place is too small.
    TooLittle(usize),
    /// It can't be made of this leather (as the finishing rules have it).
    WrongLeather,
    /// Sewn, with no thread or sinew, or too little of it; or something
    /// else in the thread's box.
    Thread,
    /// Fewer buckles than it takes, or something else among them.
    Buckles,
    /// Too few rivets, or rivets where none go.
    Rivets,
    /// Hot water with no Last in the row, on what isn't moulded, or on
    /// leather other than vegetable-tanned Leather.
    Hardening,
    /// A finish of water or brine (only oil or a potion), or with no Stamps.
    Finish,
}

impl Making<'_> {
    /// The tools of its row.
    pub fn tools(&self) -> Vec<Tool> {
        self.steps.iter().map(|step| step.tool).collect()
    }

    /// The leather it is made of: the first piece's.
    pub fn material(&self) -> Option<Material> {
        let first = self.leather.first()?;
        leather_of(first)
    }

    /// Whether the Last hardens it in hot water: the leather comes out
    /// Hardened Leather.
    pub fn hardened(&self) -> bool {
        self.water
    }

    /// The material it is finished in: its leather, hardened or not.
    pub fn finished_material(&self) -> Option<Material> {
        match self.hardened() {
            true => Some(Material::HardenedLeather),
            false => self.material(),
        }
    }

    /// Checks it, giving what it makes. Amounts are checked by `part_uses`.
    pub fn check(&self) -> Result<&'static Product, MakeRefused> {
        let construction = self.draft.request.construction;
        let product = Product::of(self.draft.kind, construction).ok_or(MakeRefused::NotMade)?;
        if !self.draft.fits() || !draft_allowed(self.draft) {
            return Err(MakeRefused::DraftUnfit);
        }
        let tools = self.tools();
        if let Some(&missing) = product.tools.iter().find(|tool| !tools.contains(tool)) {
            return Err(MakeRefused::MissingTool(missing));
        }
        self.check_leather()?;
        if self.water
            && (!tools.contains(&Tool::Last)
                || !product.moulded
                || self.material() != Some(Material::Leather))
        {
            return Err(MakeRefused::Hardening);
        }
        if product.sewn != self.thread.is_some()
            || self
                .thread
                .is_some_and(|thread| thread_grams(thread).is_none())
        {
            return Err(MakeRefused::Thread);
        }
        let buckles = self
            .metal
            .iter()
            .filter(|item| item.kind == ItemKind::Buckle);
        let rivets = self
            .metal
            .iter()
            .filter(|item| item.kind == ItemKind::Rivets);
        let others = (self.metal.iter())
            .any(|item| !matches!(item.kind, ItemKind::Buckle | ItemKind::Rivets));
        if others || buckles.count() as u32 != product.buckles {
            return Err(MakeRefused::Buckles);
        }
        if rivets.count() != usize::from(product.riveted) {
            return Err(MakeRefused::Rivets);
        }
        if matches!(self.finish, Some(Quench::Water | Quench::Brine))
            || (self.finish.is_some() && !tools.contains(&Tool::Stamps))
        {
            return Err(MakeRefused::Finish);
        }
        Ok(product)
    }

    fn check_leather(&self) -> Result<(), MakeRefused> {
        if self.leather.is_empty() {
            return Err(MakeRefused::NoLeather);
        }
        if let Some(wrong) = self
            .leather
            .iter()
            .position(|item| leather_of(item).is_none())
        {
            return Err(MakeRefused::NotLeather(wrong));
        }
        let material = self.material();
        if self.leather.iter().any(|item| leather_of(item) != material) {
            return Err(MakeRefused::MixedLeather);
        }
        Ok(())
    }

    /// The rivets carried for it, if any (counted).
    pub fn rivets(&self) -> u32 {
        (self.metal.iter())
            .filter(|item| item.kind == ItemKind::Rivets)
            .map(|item| item.count.max(1))
            .sum()
    }
}

/// A piece of leather stock's tannage, if it is one.
pub fn leather_of(item: &Item) -> Option<Material> {
    (item.stock())
        .filter(|stock| stock.stock == Stock::Leather)
        .map(|stock| stock.material)
}

/// The grams of thread a piece of thread stock or a sinew holds, if it is
/// one: a stack of sinews' top, the one used.
pub fn thread_grams(item: &Item) -> Option<u32> {
    let item = item.top();
    if let Some(stock) = item.stock() {
        return (stock.stock == Stock::Thread).then_some(stock.grams);
    }
    let part = item.butchered()?;
    matches!(&part.piece, Piece::Other(key) if key == SINEW).then_some(part.grams)
}
