//! A hireling's hands for a craft's run (`connections::hands::Hands`): a
//! working copy of its gear, sheet and recipe book, kept back afterwards
//! (`keep.rs`). What it makes goes into its pack; what has no room there is
//! handed to its owner's receive box. Practice is noted for its mob.

use shared::item::{Inventory, Item};
use shared::recipe::RecipeBook;
use shared::skill::{SkillId, Skills};

use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::hands::Hands;
use crate::ids::new_id;

/// A hireling at work.
pub(super) struct HirelingHands {
    pub(super) gear: Inventory,
    pub(super) skills: Skills,
    pub(super) book: RecipeBook,
    /// Skills practised and by how much, for its mob or save.
    pub(super) practised: Vec<(SkillId, u32)>,
    /// What had no room in its pack.
    pub(super) spilled: Vec<Item>,
}

impl HirelingHands {
    /// Hireling `i`'s hands as they are now (`None` without gear or a sheet:
    /// not a hireling made yet).
    pub(super) fn of(client: &Client, world: &ServerWorld, i: usize) -> Option<Self> {
        let (gear, skills) = super::super::mending::gear_and_sheet(client, world, i);
        Some(Self {
            gear: gear?,
            skills: skills?,
            book: client.companions.kept[i].save.recipes.clone(),
            practised: Vec::new(),
            spilled: Vec::new(),
        })
    }
}

impl Hands for HirelingHands {
    fn inventory(&self) -> &Inventory {
        &self.gear
    }

    fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.gear
    }

    fn skills(&self) -> &Skills {
        &self.skills
    }

    fn book(&mut self) -> &mut RecipeBook {
        &mut self.book
    }

    fn give(&mut self, world: &mut ServerWorld, item: Item) {
        if let Err(item) = self.gear.give(item, world.stacks, &mut new_id) {
            self.spilled.push(item);
        }
    }

    fn practise(&mut self, path: &str, amount: u32, _tick: u64) {
        if let Some(skill) = SkillId::find(path) {
            self.skills.practise(skill, amount);
            self.practised.push((skill, amount));
        }
    }
}
