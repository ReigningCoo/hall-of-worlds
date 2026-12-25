//! What a craft makes, for its draft writer's `only`. Its trap pieces (traps
//! plan PR 10): Smithing's Patterns offer its devices, Woodwork's Plans the
//! deadfall and pressure plate, Leatherwork's Templates snares and
//! tripwires. The constructions of armour it makes, of those a piece comes
//! in. The materials it works, and the footwear options they can have: felted
//! and wooden shoes are other crafts'.

use shared::armour::Construction;
use shared::item::{ItemKind, Quality};
use shared::item_form::{Field, RollRequest, choices, fields};
use shared::material::Material;
use shared::trap::{TrapCraft, pieces_made_by};

use super::option_value::{OptionValue, values};

/// The trap pieces `craft` makes, as the writer's choices.
pub fn trap_only(craft: TrapCraft) -> Vec<OptionValue> {
    (pieces_made_by(craft).into_iter())
        .map(OptionValue::Trap)
        .collect()
}

/// Armour's constructions a craft makes (`made`), as the writer's choices.
pub fn constructions_only(made: impl Fn(Construction) -> bool) -> Vec<OptionValue> {
    (Construction::ALL.into_iter())
        .filter(|&construction| made(construction))
        .map(OptionValue::Construction)
        .collect()
}

/// The materials a craft works, as the writer's choices.
pub fn materials_only(materials: &[Material]) -> Vec<OptionValue> {
    materials
        .iter()
        .copied()
        .map(OptionValue::Material)
        .collect()
}

/// The footwear options any of `kinds` can have in any of `materials`, as the
/// writer's choices.
pub fn footwear_only(kinds: &[ItemKind], materials: &[Material]) -> Vec<OptionValue> {
    use Field::{Build, Decoration, Fastening, Heel, Height, Toe};
    let mut only = Vec::new();
    for &kind in kinds.iter().filter(|&&kind| fields(kind).contains(&Build)) {
        for &material in materials {
            let request = RollRequest {
                material: Some(material),
                ..RollRequest::NONE
            };
            let found = choices(kind, Quality::Common, &request);
            for field in [Build, Height, Toe, Heel, Fastening, Decoration] {
                for value in values(field, &found) {
                    if !only.contains(&value) {
                        only.push(value);
                    }
                }
            }
        }
    }
    only
}
