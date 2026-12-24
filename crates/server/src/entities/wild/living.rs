//! How many of each home block's mobs are about (`WildAreas::living`), so a
//! block's mobs are made only when none of them is.

use crate::wilderness::WildernessMaps;

impl WildernessMaps {
    /// One of the mobs whose home is at `home` is no longer about: it died,
    /// was tamed, went home to its site, or was let go for good.
    pub(in crate::entities) fn gone(&mut self, home: (i64, i64)) {
        let block = self.wild.block_of(home.0, home.1);
        if let Some(count) = self.areas.living.get_mut(&block) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.areas.living.remove(&block);
            }
        }
    }

    /// One more whose home is at `home` is about (a boss brought back).
    pub(in crate::entities) fn came_alive(&mut self, home: (i64, i64)) {
        let block = self.wild.block_of(home.0, home.1);
        *self.areas.living.entry(block).or_default() += 1;
    }
}
