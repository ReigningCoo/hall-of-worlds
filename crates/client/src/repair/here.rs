//! What is near, found the way the server finds it
//! (`connections/bench/repair.rs`): the crafting bench faced and its tools,
//! whether in a town (its virtual Forge lends a Grindstone and an Anvil),
//! and what lies in reach.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::crafting_bench::{BenchTools, town_forge};
use shared::durability::RepairPlace;
use shared::item::Item;

use crate::common::{BenchHere, CurrentDungeon, GameView};
use crate::inventory::GroundInReach;

/// What is near now, owning what `RepairPlace` borrows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct NearNow {
    pub(super) bench: Option<BenchTools>,
    pub(super) town: bool,
    pub(super) lying: Vec<Item>,
}

impl NearNow {
    /// As the rules take it.
    pub(super) fn place(&self) -> RepairPlace<'_> {
        RepairPlace {
            bench: self.bench.as_ref(),
            town_forge: self.town,
            lying: &self.lying,
        }
    }
}

/// What finding it reads.
#[derive(SystemParam)]
pub(super) struct Near<'w> {
    view: Res<'w, State<GameView>>,
    dungeon: Res<'w, CurrentDungeon>,
    here: Res<'w, BenchHere>,
    ground: Res<'w, GroundInReach>,
}

impl Near<'_> {
    /// Whether what is near may have changed.
    pub(super) fn is_changed(&self) -> bool {
        self.view.is_changed()
            || self.dungeon.is_changed()
            || self.here.is_changed()
            || self.ground.is_changed()
    }

    /// What is near now.
    pub(super) fn now(&self) -> NearNow {
        if *self.view.get() != GameView::Dungeon {
            return NearNow::default();
        }
        let poi = self.dungeon.info.as_ref().and_then(|info| info.kind.poi());
        NearNow {
            bench: self.here.tools().cloned(),
            town: poi.is_some_and(town_forge),
            lying: self.ground.0.clone(),
        }
    }
}
