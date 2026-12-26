//! The lower floor's furniture: the common room's here, the bunk rooms' and
//! stores' in `back.rs`, the staff's own rooms' in `staff.rs`. The circle's
//! room and the corridor have none. Then its rugs and chandeliers.

mod back;
mod staff;

use super::super::{InnRoom, RoomKind};
use super::decor::rug;
use super::{GRANITE, OAK, PINE, WALNUT, piece};
use crate::board_game::BoardGame;
use crate::decor::{ChandelierStyle, Decor, RugColour, RugPattern};
use crate::door::Side;
use crate::fireplace::Fireplace;
use crate::furnishings::against_wall;
use crate::furniture::{BenchStyle, Candles, ChairStyle, Furniture, Piece, TableStyle};

/// The common room's fireplace: its west cell, against the north wall.
const FIRE: (i64, i64) = (19, 1);
/// The west ends of its tables, each 3 long in the middle row.
const TABLES_X: [i64; 4] = [8, 13, 25, 30];
const TABLES_Y: i64 = 3;

/// Every piece on the lower floor.
pub(super) fn pieces(rooms: &[InnRoom]) -> Vec<Piece> {
    let mut pieces = common_room();
    for room in rooms {
        let (Some(&rect), Some(door)) = (room.rects.first(), room.door) else {
            continue;
        };
        match room.kind {
            RoomKind::StaffRoom(whose) => pieces.extend(staff::pieces(whose, rect, door)),
            kind => pieces.extend(back::pieces(kind, (rect.x, rect.y))),
        }
    }
    pieces
}

/// A fire with armchairs before it, tables with benches either side of them,
/// and a game of chess at the far end; the stairs' corner is left clear.
fn common_room() -> Vec<Piece> {
    let (fx, fy) = FIRE;
    let fireplace = Furniture::Fireplace {
        fireplace: Fireplace { length: 3 },
    };
    let mut pieces = vec![against_wall(fireplace, FIRE, (3, 1), Side::North, GRANITE)];
    let armchair = chair(ChairStyle::PanelBack, true);
    for x in [fx, fx + 2] {
        pieces.push(piece(armchair, (x, fy + 2), (1, 1), Side::North, WALNUT));
    }
    let table = Furniture::Table {
        style: TableStyle::Trestle,
    };
    let bench = Furniture::Bench {
        style: BenchStyle::SplayedPlank,
    };
    let y = TABLES_Y;
    for x in TABLES_X {
        pieces.push(piece(table, (x, y), (3, 1), Side::East, PINE));
        pieces.push(piece(bench, (x, y - 1), (3, 1), Side::South, PINE));
        pieces.push(piece(bench, (x, y + 1), (3, 1), Side::North, PINE));
        pieces.push(candles(Candles::Candlestick, (x + 1, y)));
    }
    let game = Furniture::GamesTable {
        game: BoardGame::Chess,
    };
    let stool = chair(ChairStyle::Stool, false);
    pieces.push(piece(game, (37, y), (1, 1), Side::East, OAK));
    pieces.push(piece(stool, (36, y), (1, 1), Side::East, OAK));
    pieces.push(piece(stool, (38, y), (1, 1), Side::West, OAK));
    pieces
}

fn chair(style: ChairStyle, arms: bool) -> Furniture {
    Furniture::Chair { style, arms }
}

fn candles(candles: Candles, at: (i64, i64)) -> Piece {
    let furniture = Furniture::Candles { candles };
    piece(furniture, at, (1, 1), Side::South, OAK)
}

/// Chandeliers over the common room's tables, a rug before its fire and one
/// in Garrick's room, and runners down the corridor's long sides.
pub(super) fn decor() -> Vec<Decor> {
    let mut decor: Vec<Decor> = (TABLES_X.into_iter())
        .map(|x| Decor::Chandelier {
            at: (x + 1, TABLES_Y),
            style: ChandelierStyle::ALL[0],
        })
        .collect();
    let before_fire = (FIRE.0, FIRE.1 + 1);
    decor.push(rug(
        before_fire,
        (3, 2),
        RugPattern::Braided,
        RugColour::Walnut,
    ));
    decor.push(rug(
        (19, 46),
        (4, 2),
        RugPattern::Medallion,
        RugColour::Madder,
    ));
    for x in [5, 34] {
        for y in [18, 25, 32, 38] {
            decor.push(rug((x, y), (2, 4), RugPattern::Striped, RugColour::Indigo));
        }
    }
    decor
}
