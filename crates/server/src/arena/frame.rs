//! A frame: everyone on the field at one tick, as the arena sees them. A bout
//! is its frames, one a tick, from which it is scored and its replay written.

use shared::id::Id;

use super::BotView;
use crate::entities::arena_view::MobView;

/// Everyone at one tick.
#[derive(Clone, Debug)]
pub(super) struct Frame {
    pub tick: u64,
    /// The mobs alive on the level.
    pub mobs: Vec<MobView>,
    /// Every bot, on the level or not.
    pub bots: Vec<BotView>,
}

impl Frame {
    /// The mob with this id, if it is still about.
    pub(super) fn mob(&self, id: Id) -> Option<&MobView> {
        self.mobs.iter().find(|mob| mob.id == id)
    }

    /// The bots still on the level.
    pub(super) fn standing(&self) -> impl Iterator<Item = &BotView> {
        self.bots.iter().filter(|bot| bot.on.is_some())
    }

    /// The cell of everyone on the level who isn't a mob.
    pub(super) fn bot_cells(&self) -> Vec<(i64, i64)> {
        self.standing()
            .filter_map(|bot| bot.on.map(|(_, at)| at))
            .collect()
    }
}
