//! `TrapForm`: one trap item as made (`ItemForm::Trap`), for both kinds.

use serde::{Deserialize, Serialize};

use super::TrapPiece;
use crate::item::Shape;

/// What a trap item is: its device or trigger, which gives its name, cells
/// and weight. Its quality, any poison (`Item::coating`) and wear are the
/// item's own.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrapForm {
    pub piece: TrapPiece,
}

impl TrapForm {
    pub fn name(&self) -> String {
        self.piece.name().to_string()
    }

    pub fn shape(&self) -> Shape {
        let (width, height) = self.piece.cells();
        Shape::rectangle(width, height)
    }

    pub fn grams(&self) -> u32 {
        self.piece.grams()
    }
}
