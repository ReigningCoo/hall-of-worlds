//! What a dark gate's guards need of the live areas (`entities::guards`).

use std::collections::BTreeSet;

use shared::wilderness::BlockPos;

use super::super::Mob;
use super::WildAreas;

impl WildAreas {
    /// Whether nobody is in the wilderness.
    pub(in crate::entities) fn none(&self) -> bool {
        self.areas.is_empty()
    }

    /// The area holding a block, and the cell of a player in it, whose frame
    /// round the planet its mobs are in.
    pub(in crate::entities) fn holding(&self, block: BlockPos) -> Option<(u32, (i64, i64))> {
        let &area = self.owner.get(&block)?;
        Some((area, self.areas.get(&area)?.at))
    }

    /// The blocks areas have taken in since this was last asked.
    pub(in crate::entities) fn lately_taken(&mut self) -> BTreeSet<BlockPos> {
        std::mem::take(&mut self.taken)
    }

    /// The mobs kept where areas have let go of the ground.
    pub(in crate::entities) fn kept_mobs(&self) -> impl Iterator<Item = &Mob> {
        self.kept.values().flat_map(|(mobs, _)| mobs)
    }
}
