//! A furniture item's choices (`choices`): its designs, their sizes and
//! any tree's wood.

use super::choices::Choices;
use super::request::RollRequest;
use crate::item::ItemKind;
use crate::material::Material;

/// A furniture item's designs, the sizes the design asked for comes in (else
/// any of the kind's), and any tree's wood.
pub(super) fn furniture_choices(kind: ItemKind, request: &RollRequest) -> Choices {
    use crate::furniture::{designs, sizes};
    let designs = designs(kind);
    let mut furniture_sizes: Vec<(u8, u8)> = match request.furniture {
        Some(asked) if designs.contains(&asked) => sizes(asked),
        _ => designs.iter().flat_map(|&design| sizes(design)).collect(),
    };
    furniture_sizes.sort();
    furniture_sizes.dedup();
    let mut materials: Vec<Material> = (crate::material::WOODS.iter())
        .map(|wood| wood.material)
        .collect();
    materials.sort();
    Choices {
        furniture: designs,
        furniture_sizes,
        materials,
        ..Choices::default()
    }
}
