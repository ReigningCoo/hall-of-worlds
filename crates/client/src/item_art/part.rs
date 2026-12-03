//! Smithing's part items (smithing plan PR 5, `shared::part`): a simple
//! model of each built in millimetres with the weapons' kit
//! (`ranged::model`), all of the part's own metal, fitted to its cells in
//! proportion. Buckles, rivets, hoops and fittings are `small.rs`'s; weapon
//! heads, arrowheads and prods `heads.rs`'s.

use bevy::prelude::*;
use shared::cask::CaskSize;
use shared::item::{Item, Quality};
use shared::item_form::ItemForm;
use shared::material::Material;
use shared::part::{BuckleShape, Fitting, HeadOf, PartForm};
use shared::ranged::Head;

use super::Part;
use crate::item_art::ranged::fit::Fit;
use crate::item_art::ranged::model::{Model, Stuff};
use crate::item_art::ranged::stuff::Palette;

mod heads;
mod small;

/// What a part's picture shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shown {
    Buckle(BuckleShape),
    Rivets,
    Head(HeadOf),
    Arrowheads(Head),
    BoltHeads(Head),
    Hoops(CaskSize),
    Prod,
    Fittings(Fitting),
}

/// How a part looks: what it is, its metal and quality, and its item's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PartLook {
    pub shown: Shown,
    pub metal: Material,
    pub quality: Option<Quality>,
    pub cells: (u8, u8),
}

impl PartLook {
    /// A part item's look; `None` for anything else.
    pub fn of(item: &Item) -> Option<Self> {
        let Some(ItemForm::Part(part)) = &item.form else {
            return None;
        };
        let shown = match part {
            PartForm::Buckle { shape, .. } => Shown::Buckle(*shape),
            PartForm::Rivets { .. } => Shown::Rivets,
            PartForm::Head(fitted) => Shown::Head(HeadOf::of(fitted.becomes)?),
            PartForm::Arrowheads { head, .. } => Shown::Arrowheads(*head),
            PartForm::BoltHeads { head, .. } => Shown::BoltHeads(*head),
            PartForm::CaskHoops { size, .. } => Shown::Hoops(*size),
            PartForm::Prod(_) => Shown::Prod,
            PartForm::Fittings { fitting, .. } => Shown::Fittings(*fitting),
        };
        let shape = part.shape();
        Some(Self {
            shown,
            metal: part.metal(),
            quality: item.quality,
            cells: (shape.width, shape.height),
        })
    }
}

/// The model of what is shown.
fn build(shown: Shown) -> Model {
    let mut model = Model::default();
    match shown {
        Shown::Buckle(shape) => small::buckle(&mut model, shape),
        Shown::Rivets => small::rivets(&mut model),
        Shown::Hoops(_) => small::hoops(&mut model),
        Shown::Fittings(fitting) => small::fittings(&mut model, fitting),
        Shown::Head(head) => heads::weapon_head(&mut model, head),
        Shown::Arrowheads(head) => heads::arrowheads(&mut model, head, false),
        Shown::BoltHeads(head) => heads::arrowheads(&mut model, head, true),
        Shown::Prod => heads::prod(&mut model),
    }
    // Turned a little, so flat metal catches the light rather than glaring
    // white; hoops tipped back to show them as rings lying down.
    let turn = match shown {
        Shown::Hoops(_) => Quat::from_rotation_x(1.1),
        _ => Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.3),
    };
    for triangles in &mut model.triangles {
        for triangle in triangles.iter_mut() {
            *triangle = triangle.map(|corner| turn * corner);
        }
    }
    model
}

/// A part's picture (`Look::Part`), all of its metal.
pub(super) fn part_parts(
    look: &PartLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(look.shown);
    let mut palette = Palette::new(look.metal, look.metal, look.metal);
    palette.quality = look.quality;
    let material = |_: Stuff| palette.material(Stuff::Main);
    crate::item_art::ranged::parts(&model, look.cells, Fit::Even, material, meshes, materials)
}

#[cfg(test)]
mod tests;
