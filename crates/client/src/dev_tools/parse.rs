//! Reading positions, cells and tokens from environment variables.

use bevy::prelude::*;
use shared::dungeon::Cell;

use crate::common::{Attitude, Token, TokenSize};

/// `attitude` or `attitude,size`, both numbers.
pub(super) fn parse_token(text: &str) -> Option<Token> {
    let mut numbers = text.split(',').map(|n| n.trim().parse::<usize>().ok());
    let attitude = numbers.next()??;
    token_of(attitude, numbers.next().flatten())
}

/// The player's token from indexes into `Attitude::ALL` and `TokenSize::ALL`
/// (`Default` if none).
pub(super) fn token_of(attitude: usize, size: Option<usize>) -> Option<Token> {
    Some(Token {
        attitude: *Attitude::ALL.get(attitude)?,
        size: size
            .and_then(|n| TokenSize::ALL.get(n).copied())
            .unwrap_or_default(),
        standing: true,
        ..default()
    })
}

/// `dx,dy,kind`, as in `HOW_DEBUG_CELLS`.
pub(super) fn parse_cell(text: &str) -> Option<(i64, i64, Cell)> {
    let (position, kind) = text.rsplit_once(',')?;
    let (dx, dy) = parse_pos(position)?;
    Some((dx, dy, cell_kind(kind)?))
}

/// A kind of cell by the name `HOW_DEBUG_CELLS` uses.
fn cell_kind(name: &str) -> Option<Cell> {
    Some(match name.trim() {
        "floor" => Cell::Floor,
        "wall" => Cell::Wall,
        "door" => Cell::Door,
        "secret" => Cell::SecretDoor,
        "window" => Cell::Window,
        "water" => Cell::Water,
        "shallows" => Cell::Shallows,
        "murky" => Cell::MurkyWater,
        "mud" => Cell::Mud,
        "lava" => Cell::Lava,
        "hole" => Cell::Hole,
        "ground" => Cell::Ground,
        "covered" => Cell::CoveredGround,
        _ => return None,
    })
}

pub(super) fn parse_pos(text: &str) -> Option<(i64, i64)> {
    let (x, y) = text.split_once(',')?;
    Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
}
