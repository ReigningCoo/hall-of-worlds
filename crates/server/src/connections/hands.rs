//! Whose hands a craft's run works with (companions' home plan PR 11): a
//! player's, or a hireling working for its owner (`crate::companions`'
//! `work`). Each craft's run (`cook_run.rs`, the repair's) takes `Hands`
//! rather than a client, so the same rules use up, make, give and practise
//! for either; only the asking, the wind-up and what is told differ.

use shared::fungus::FungusDef;
use shared::item::{Inventory, Item};
use shared::recipe::RecipeBook;
use shared::skill::Skills;
use shared::tutorial::Deed;

use super::Client;
use super::give::{give, practise};
use crate::ServerWorld;

/// Someone working at a craft.
pub(crate) trait Hands {
    /// What they carry and wear.
    fn inventory(&self) -> &Inventory;
    fn inventory_mut(&mut self) -> &mut Inventory;
    /// Their skill sheet.
    fn skills(&self) -> &Skills;
    /// Their recipe book.
    fn book(&mut self) -> &mut RecipeBook;
    /// Something made or handed back: into what they carry, or wherever
    /// what doesn't fit goes.
    fn give(&mut self, world: &mut ServerWorld, item: Item);
    /// Practice in the skill at `path`.
    fn practise(&mut self, path: &str, amount: u32, tick: u64);
    /// Handling a fungus (a player's gloves and breath); nothing by default.
    fn handle_fungus(&mut self, _def: &FungusDef, _tick: u64) {}
    /// A deed for The Way Inn's tutorial; nothing by default.
    fn deed(&mut self, _deed: Deed) {}
}

impl Hands for Client {
    fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    fn inventory_mut(&mut self) -> &mut Inventory {
        self.unsaved = true;
        &mut self.inventory
    }

    fn skills(&self) -> &Skills {
        &self.sheet.skills
    }

    fn book(&mut self) -> &mut RecipeBook {
        &mut self.sheet.book
    }

    fn give(&mut self, world: &mut ServerWorld, item: Item) {
        give(self, world, item);
    }

    fn practise(&mut self, path: &str, amount: u32, tick: u64) {
        practise(self, path, amount, tick);
    }

    fn handle_fungus(&mut self, def: &FungusDef, tick: u64) {
        super::fungus_harm::handle_fungus(self, def, tick);
    }

    fn deed(&mut self, deed: Deed) {
        crate::quests::tutorial::deed(self, deed);
    }
}
