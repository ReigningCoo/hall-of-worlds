//! What lies on a bench: one place per kind of tool its craft takes, a
//! Range's or Tailor's Table's storage space, a hearth's fire, and a Tannery's Vat.

use serde::{Deserialize, Serialize};

use super::Craft;
use crate::campfire::Campfire;
use crate::id::Id;
use crate::item::{Item, ItemKind};

/// How many things a Range's or Tailor's Table's storage space holds (each a stack as put),
/// Claude's first guess.
pub const STORAGE_PLACES: usize = 8;

/// A bench's tools, the server's to keep: at most one of each kind its craft
/// takes, in the craft's order; for a Range, food left in its storage; for a
/// hearth, whether it is always lit and its fire of kindling otherwise.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BenchTools {
    pub craft: Craft,
    tools: Vec<Item>,
    /// A Range's or Tailor's Table's storage, in the order put (`STORAGE_PLACES` at most).
    #[serde(default)]
    storage: Vec<Item>,
    /// A hearth lit by the household for good (towers', castles'), needing
    /// no kindling (`hearth::always_lit`).
    #[serde(default)]
    pub always_lit: bool,
    /// A hearth's fire of kindling (`campfire::Campfire`'s burning; no Ash).
    #[serde(default)]
    pub fire: Option<Campfire>,
    /// A Tannery's Vat: the hides soaking in it (`shared::tanning`,
    /// leatherwork plan PR 5).
    #[serde(default)]
    pub vat: Vec<crate::tanning::VatHide>,
}

/// Why a bench won't take an item. Only ever this one answer, so trying
/// things never tells a player which kinds a craft takes (owner's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotTaken;

impl BenchTools {
    /// An empty bench for `craft`, unlit.
    pub fn new(craft: Craft) -> Self {
        Self {
            craft,
            tools: Vec::new(),
            storage: Vec::new(),
            always_lit: false,
            fire: None,
            vat: Vec::new(),
        }
    }

    /// Its tools, in the craft's order.
    pub fn tools(&self) -> &[Item] {
        &self.tools
    }

    /// Its tools, to wear them (`durability`'s `wear_tool`).
    pub(crate) fn tools_mut(&mut self) -> &mut [Item] {
        &mut self.tools
    }

    /// What lies in its storage space, in the order put.
    pub fn storage(&self) -> &[Item] {
        &self.storage
    }

    /// Its storage, for food's clocks to run (`food`'s
    /// `settle_lying_food`).
    pub fn storage_mut(&mut self) -> &mut [Item] {
        &mut self.storage
    }

    /// Its tools, then its storage: everything on it.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.tools.iter().chain(&self.storage)
    }

    /// The same, to change in place.
    pub(crate) fn items_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        self.tools.iter_mut().chain(&mut self.storage)
    }

    /// The tool of `kind` on it, if any.
    pub fn tool(&self, kind: ItemKind) -> Option<&Item> {
        self.tools.iter().find(|tool| tool.kind == kind)
    }

    /// Whether it holds a tool of `kind`.
    pub fn has(&self, kind: ItemKind) -> bool {
        self.tool(kind).is_some()
    }

    /// Whether it gives a fired bench's heat at `now` (server seconds), a
    /// hearth's for cooking (`Craft::is_fired`): always lit, or its fire still
    /// burning.
    pub fn is_lit(&self, now: u64) -> bool {
        self.craft.is_fired()
            && (self.always_lit || self.fire.as_ref().is_some_and(|fire| fire.is_lit(now)))
    }

    /// Puts `item` in its kind's place, giving back the tool that was there
    /// (a swap); food (a Dish or intermediate) goes in a Range's storage,
    /// cloth, thread and work pieces in a Tailor's Table's, while there is
    /// room. Anything else is refused: a kind the craft
    /// doesn't take (or, on a Workbench, an item of its kind that isn't the
    /// tool: `Craft::takes_item`), more than one tool at once, or a full
    /// storage.
    pub fn put(&mut self, item: Item) -> Result<Option<Item>, NotTaken> {
        let order = self.craft.tools();
        let Some(place) = order.iter().position(|&kind| kind == item.kind) else {
            return self.store(item).map(|()| None);
        };
        if item.count() != 1 || !self.craft.takes_item(&item) {
            return Err(NotTaken);
        }
        let old = self.tools.iter().position(|tool| tool.kind == item.kind);
        let old = old.map(|at| self.tools.remove(at));
        let rank = |tool: &Item| order.iter().position(|&kind| kind == tool.kind);
        let at = self
            .tools
            .iter()
            .take_while(|tool| rank(tool) < Some(place));
        let at = at.count();
        self.tools.insert(at, item);
        Ok(old)
    }

    /// Puts something its storage takes (`Craft::stores`: a Range's food, a
    /// Tailor's Table's cloth, thread and work pieces) into it, if there is
    /// room.
    fn store(&mut self, item: Item) -> Result<(), NotTaken> {
        if !self.craft.stores(item.kind) || self.storage.len() >= STORAGE_PLACES {
            return Err(NotTaken);
        }
        self.storage.push(item);
        Ok(())
    }

    /// Takes the tool or stored thing `id` off, if it is on it.
    pub fn take(&mut self, id: Id) -> Option<Item> {
        if let Some(at) = self.tools.iter().position(|tool| tool.id == id) {
            return Some(self.tools.remove(at));
        }
        let at = self.storage.iter().position(|item| item.id == id)?;
        Some(self.storage.remove(at))
    }
}
