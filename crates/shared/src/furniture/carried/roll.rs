//! Rolling a furniture item, as Give Item and Woodwork's finishing make them:
//! its design, size and wood rolled, or as asked.

use super::super::Wood;
use super::{FurnitureForm, designs, sizes};
use crate::item::ItemKind;
use crate::item_form::{Field, Refused, RollRequest};
use crate::rng::Rng;

/// The furniture item of `kind` a request asks for: its design
/// (`furniture`, one of the kind's), its size (`furniture_size`, one the
/// design comes in) and its wood (`material`, any tree's wood), each rolled
/// unless asked; the wood by how often furnishing uses each.
pub fn furniture_to(
    rng: &mut Rng,
    kind: ItemKind,
    request: &RollRequest,
) -> Result<FurnitureForm, Refused> {
    let designs = designs(kind);
    let furniture = match request.furniture {
        Some(asked) if designs.contains(&asked) => asked,
        Some(_) => return Err(Refused(Field::Furniture)),
        None if designs.is_empty() => return Err(Refused(Field::Furniture)),
        None => designs[rng.range_u64(0, designs.len() as u64) as usize],
    };
    let sizes = sizes(furniture);
    let size = match request.furniture_size {
        Some(asked) if sizes.contains(&asked) => asked,
        Some(_) => return Err(Refused(Field::FurnitureSize)),
        None => sizes[rng.range_u64(0, sizes.len() as u64) as usize],
    };
    let wood = match request.material {
        Some(wood) if wood.wood().is_some() => wood,
        Some(_) => return Err(Refused(Field::Material)),
        None => rng.pick_weighted(&Wood::WEIGHTS).material(),
    };
    Ok(FurnitureForm {
        furniture,
        size,
        wood,
    })
}
