//! Whose hands a craft's run works with (companions' home plan PR 11): a
//! player's, or a hireling working for its owner (`crate::companions`'
//! `work`). Each craft's run (`cook_run.rs`, the repair's) takes `Hands`
//! rather than a client, so the same rules use up, make, give and practise
//! for either; only the asking, the wind-up and what is told differ.

use shared::alchemy::{Known, Planned, lesson};
use shared::fungus::FungusDef;
use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::protocol::ServerMessage;
use shared::recipe::RecipeBook;
use shared::skill::Skills;
use shared::tutorial::Deed;

use super::Client;
use super::give::{give, practise};
use crate::ServerWorld;
use crate::ground::{all_lying, lying_stack, replace_lying, take_lying};
use crate::ids::new_id;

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
    /// What a craft's run made, about to be given: a player's panel shows
    /// it; nothing by default.
    fn show_made(&mut self, _item: &Item) {}
    /// Practice in the skill at `path`.
    fn practise(&mut self, path: &str, amount: u32, tick: u64);
    /// Handling a fungus (a player's gloves and breath); nothing by default.
    fn handle_fungus(&mut self, _def: &FungusDef, _tick: u64) {}
    /// A deed for The Way Inn's tutorial; nothing by default.
    fn deed(&mut self, _deed: Deed) {}

    /// What a successful Alchemy run taught of an effect (players only:
    /// hirelings keep no herb knowledge).
    fn learn_lesson(&mut self, _planned: &Planned) {}
    /// Whose work it is (a town's Vat keeps hides by them): a player's own
    /// id, a hireling's owner's.
    fn whose(&self) -> Id;
    /// `item` (its whole stack) lying in their reach, as it is.
    fn lying(&self, world: &mut ServerWorld, item: Id) -> Option<Item>;
    /// Everything lying in their reach, stack by stack.
    fn all_lying(&self, world: &mut ServerWorld) -> Vec<Item>;
    /// Takes `item` (its whole stack) from where it lies in their reach.
    fn take_lying(&mut self, world: &mut ServerWorld, item: Id) -> Option<Item>;
    /// Puts `item` in place of the one with its id lying in their reach.
    fn replace_lying(&mut self, world: &mut ServerWorld, item: Item);
}

/// Takes the whole of piece `id`: carried, else lying in reach.
pub(crate) fn take_piece(hands: &mut impl Hands, world: &mut ServerWorld, id: Id) -> Option<Item> {
    if hands.inventory().carried_piece(id).is_some() {
        return hands.inventory_mut().take_one(id, &mut new_id);
    }
    hands.take_lying(world, id)
}

/// Puts `left`, what is left of a piece, back where it was: carried, else
/// lying in reach.
pub(crate) fn keep_rest(hands: &mut impl Hands, world: &mut ServerWorld, left: Item) {
    if hands.inventory().carried_piece(left.id).is_some() {
        hands.inventory_mut().replace_carried(left);
        return;
    }
    hands.replace_lying(world, left);
}

/// Changes one of carried stack `id` by `change`: in place if it is alone,
/// else its top one taken off, changed and given back (a stack's others
/// stay as they are). `false`, and nothing changed, if it couldn't be.
pub(crate) fn change_one(
    hands: &mut impl Hands,
    world: &mut ServerWorld,
    id: Id,
    change: impl FnOnce(&Item) -> Item,
) -> bool {
    let Some(stack) = hands.inventory().find(id) else {
        return false;
    };
    if stack.count() == 1 {
        let changed = change(stack);
        return hands.inventory_mut().replace_carried(changed);
    }
    let Some(one) = hands.inventory_mut().take_one(id, &mut new_id) else {
        return false;
    };
    hands.give(world, change(&one));
    true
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

    fn show_made(&mut self, item: &Item) {
        for item in self.as_seen(vec![item.clone()]) {
            self.link.send(&ServerMessage::Made(Box::new(item)));
        }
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

    fn learn_lesson(&mut self, planned: &Planned) {
        let sheet = &mut self.sheet;
        let known = Known {
            herbs: &sheet.herbs,
            fungi: &sheet.fungi,
        };
        if let Some(lesson) = lesson(planned, known) {
            lesson.learn(&mut sheet.herbs, &mut sheet.fungi);
        }
    }

    fn whose(&self) -> Id {
        self.entity_id()
    }

    fn lying(&self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        lying_stack(self, world, item).ok()
    }

    fn all_lying(&self, world: &mut ServerWorld) -> Vec<Item> {
        all_lying(self, world)
    }

    fn take_lying(&mut self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        let taken = take_lying(self, world, item).ok();
        self.ground_told.again |= taken.is_some();
        taken
    }

    fn replace_lying(&mut self, world: &mut ServerWorld, item: Item) {
        replace_lying(self, world, item);
        self.ground_told.again = true;
    }
}
