//! Furniture that is no longer there (a piece taken back, woodwork plan PR
//! 6): a cell sent again without the piece that covered it loses it.

use shared::furniture::Piece;
use shared::protocol::LevelChunk;

use super::CurrentDungeon;

impl CurrentDungeon {
    /// Takes off any piece covering a cell `chunk` sends that the chunk no
    /// longer carries, on the floor or standing on furniture.
    pub(super) fn drop_gone_furniture(&mut self, chunk: &LevelChunk) {
        let sent = |piece: &Piece| chunk.furniture.contains(piece);
        for (x, y, _) in chunk.cells() {
            if let Some(&gone) = self.level.furniture_at(x, y).filter(|p| !sent(p)) {
                self.level.remove_furniture(gone.at);
            }
            if let Some(&gone) = self.level.furniture_on_top_at(x, y).filter(|p| !sent(p)) {
                self.level.remove_on_top(gone.at);
            }
        }
    }
}
