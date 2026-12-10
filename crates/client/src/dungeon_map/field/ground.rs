//! What a field's cell's ground is, ruined fields included: drawn as any
//! outside ground (`outdoor_ground`), with this kind.

use shared::site::FieldLook;

use super::super::outdoor_ground::GroundKind;
use super::{RUINED_TILES, Stage};

/// What the ground of a cell of a ruined field has gone back to: mostly grass,
/// some still ploughed, some (`None`) the land's own. All clients agree.
pub(super) fn ruined_ground(x: i64, y: i64) -> Option<GroundKind> {
    match RUINED_TILES.at(&[x, y]) % 100 {
        0..20 => None,
        20..40 => Some(GroundKind::Furrows),
        _ => Some(GroundKind::SparseGrass),
    }
}

/// The ground of a field's cell, or `None` for the land's own.
pub fn field_ground(fields: &[FieldLook], ruined: bool, x: i64, y: i64) -> Option<GroundKind> {
    if ruined {
        return ruined_ground(x, y);
    }
    let field = fields.iter().find(|field| field.contains(x, y))?;
    Some(match Stage::of(field) {
        Stage::Ploughed => GroundKind::Furrows,
        Stage::Trodden => GroundKind::Dirt,
        Stage::Grass | Stage::Short => GroundKind::SparseGrass,
    })
}
