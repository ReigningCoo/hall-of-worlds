//! The staff's own rooms, 3 deep from the door, everything against the far
//! wall as seen from it (`bedroom::Frame`): a bed at the start of the wall, a
//! chest beside it, a table to write at in the middle and a wardrobe at the
//! end. The room nobody has is made up, with nothing to sit at. Garrick's has
//! a double bed, two armchairs and a game of chess.

use super::super::super::StaffRoom;
use super::super::bedroom::Frame;
use super::super::bedroom::layout::{Wall, bed, chest, wardrobe};
use super::super::{OAK, WALNUT, piece};
use super::{candles, chair};
use crate::board_game::BoardGame;
use crate::chest::{Chest, Wardrobe};
use crate::door::Side;
use crate::furniture::{Bed, Candles, ChairStyle, Furniture, Piece, TableStyle};
use crate::site::Rect;

/// The row against the far wall, and the one before it.
const BACK: i64 = 2;
const BEFORE: i64 = 1;

/// The pieces of the room `whose`, its floor `rect` and its door `door`.
pub(super) fn pieces(whose: StaffRoom, rect: Rect, door: (i64, i64)) -> Vec<Piece> {
    let frame = Frame::of(rect, door);
    let last = rect.width.max(rect.height) - 1;
    let garrick = whose == StaffRoom::Garrick;
    let (kind, wide) = match garrick {
        true => (Bed::Double, 2),
        false => (Bed::Single, 1),
    };
    let far = Wall::Far;
    let mut pieces: Vec<Piece> = [
        bed(kind, (0, BEFORE), (wide - 1, BACK), far),
        chest(Chest::Small, (wide, BACK), (wide, BACK), far),
        wardrobe(Wardrobe::Wide, (last - 1, BACK), (last, BACK), far),
    ]
    .iter()
    .map(|one| frame.piece(one))
    .collect();
    if whose == StaffRoom::Nobody {
        return pieces;
    }
    pieces.extend(desk(&frame, last / 2));
    if garrick {
        pieces.extend(chess(&frame, last - 3));
    }
    pieces
}

/// A small table against the far wall, a chair drawn up to it and a candle.
fn desk(frame: &Frame, across: i64) -> [Piece; 3] {
    let table = Furniture::Table {
        style: TableStyle::Joined,
    };
    let (at, wall) = (frame.cell((across, BACK)), frame.wall(Wall::Far));
    let seat = chair(ChairStyle::LadderBack, false);
    [
        piece(table, at, (1, 1), wall.opposite(), OAK),
        piece(seat, frame.cell((across, BEFORE)), (1, 1), wall, OAK),
        candles(Candles::Candlestick, at),
    ]
}

/// A game of chess between two armchairs, along the middle row; the room's
/// door is in its north wall.
fn chess(frame: &Frame, across: i64) -> [Piece; 3] {
    let game = Furniture::GamesTable {
        game: BoardGame::Chess,
    };
    let armchair = chair(ChairStyle::PanelBack, true);
    let at = |step| frame.cell((across + step, BEFORE));
    [
        piece(game, at(0), (1, 1), Side::East, WALNUT),
        piece(armchair, at(-1), (1, 1), Side::East, WALNUT),
        piece(armchair, at(1), (1, 1), Side::West, WALNUT),
    ]
}
