//! Traps' and triggers' pictures (`shared::trap::TrapPiece`), as they are
//! carried, before they are set: a noose, open jaws, a plate of spikes and so
//! on. Built in millimetres with the weapons' kit (`ranged::model`).

mod devices;

use bevy::prelude::*;
use shared::item::{Item, Quality};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::trap::{Device, TrapPiece, TriggerItem};

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::Model;
use crate::item_art::ranged::stuff::Palette;

/// How a trap item looks: which it is, and its quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TrapLook {
    pub piece: TrapPiece,
    pub quality: Option<Quality>,
}

impl TrapLook {
    /// A trap's or trigger's look; `None` for anything else, and for what is
    /// never an item (a pit, a trapdoor, poured oil).
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Trap(form)) = &item.form else {
            return None;
        };
        form.piece.is_item().then_some(Self {
            piece: form.piece,
            quality: item.quality,
        })
    }
}

/// The model of what is shown.
fn build(piece: TrapPiece) -> Model {
    let mut model = Model::default();
    let m = &mut model;
    match piece {
        TrapPiece::Device(device) => match device {
            Device::Snare => devices::snare(m),
            Device::JawTrap => devices::jaws(m),
            Device::Spikes => devices::spikes(m),
            Device::Caltrops => devices::caltrops(m),
            Device::ArrowTrap => devices::arrows(m),
            Device::Net => devices::net(m),
            Device::Deadfall => devices::deadfall(m),
            Device::Gas => devices::gas(m),
            Device::Alarm => devices::alarm(m),
            Device::Needle => devices::needle(m),
            // Never items.
            Device::Pit { .. } | Device::Trapdoor | Device::Flaming(_) => {}
        },
        TrapPiece::Trigger(TriggerItem::Tripwire) => devices::tripwire(m),
        TrapPiece::Trigger(TriggerItem::PressurePlate) => devices::plate(m),
    }
    // Seen a little from above, so flat things show their thickness.
    let turn = Quat::from_rotation_x(0.35);
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

/// A trap's picture (`Look::Trap`): iron, oak and hemp.
pub(super) fn trap_parts(
    look: &TrapLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let mut palette = Palette::new(Material::Iron, Material::Oak, Material::Hemp);
    palette.quality = look.quality;
    crate::item_art::ranged::parts(
        &build(look.piece),
        look.piece.cells(),
        Fit::Even,
        |stuff| palette.material(stuff),
        meshes,
        materials,
    )
}

#[cfg(test)]
mod tests;
