//! A hireling's hands for a craft's run (`connections::hands::Hands`): a
//! working copy of its gear, sheet and recipe book, kept back afterwards
//! (`keep.rs`). What it makes goes into its pack; what has no room there is
//! handed to its owner's receive box. Practice is noted for its mob.

use shared::id::Id;
use shared::item::{Inventory, Item};
use shared::recipe::RecipeBook;
use shared::skill::{SkillId, Skills};

use crate::ServerWorld;
use crate::connections::Client;
use crate::connections::hands::Hands;
use crate::ground::Reach;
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
    /// Its owner's id, whose work it is.
    pub(super) owner: Id,
    /// What lies in its reach, on its owner's level (PR 12a).
    pub(super) reach: Option<Reach>,
    /// Whether it took or changed something lying in reach.
    pub(super) ground_changed: bool,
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
            owner: client.entity_id(),
            reach: None,
            ground_changed: false,
        })
    }
}

impl HirelingHands {
    /// How big it is: its circle on levels, and its reach.
    pub(super) fn size(&self) -> shared::creature::Size {
        self.gear.creature.def().size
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

    fn whose(&self) -> Id {
        self.owner
    }

    fn lying(&self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        self.reach?.lying(world, item)
    }

    fn all_lying(&self, world: &mut ServerWorld) -> Vec<Item> {
        self.reach.map_or(Vec::new(), |reach| reach.all(world))
    }

    fn take_lying(&mut self, world: &mut ServerWorld, item: Id) -> Option<Item> {
        let taken = self.reach?.take(world, item);
        self.ground_changed |= taken.is_some();
        taken
    }

    fn replace_lying(&mut self, world: &mut ServerWorld, item: Item) {
        if let Some(reach) = self.reach {
            reach.replace(world, item);
            self.ground_changed = true;
        }
    }
}
