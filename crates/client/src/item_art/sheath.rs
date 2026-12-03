//! Sheaths, scabbards and frogs (leatherwork plan PR 1, `shared::sheath`):
//! built in millimetres with the weapons' kit (`ranged::model`), throat up,
//! for their pictures and hung at a hip on a creature's model (`hung_on`): the
//! first at the left hip, a second at the right. A sheath or scabbard tapers
//! from its throat to its tip, a wooden one a little thicker, with a metal
//! locket and chape when fitted and a strap to the belt; a frog is a leather
//! loop on a tab, or a metal ring on one (a hanger). The weapon in one is
//! drawn with it (`sheathed.rs`: leatherwork plan PR 2).

use bevy::prelude::*;
use shared::body::Layout;
use shared::item::Quality;
use shared::sheath::{Hanger, SheathForm};

use super::armour::set::Coloured;
use super::ranged::fit::Fit;
use super::ranged::model::{self, Model, Stuff};
use super::ranged::stuff::Palette;
use super::{Look, Part};

mod sheathed;

/// How a holder looks: its form, quality and item's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SheathLook {
    pub form: SheathForm,
    pub quality: Option<Quality>,
    pub cells: (u8, u8),
}

impl SheathLook {
    pub fn new(form: SheathForm, quality: Option<Quality>) -> Self {
        let shape = form.shape();
        Self {
            form,
            quality,
            cells: (shape.width, shape.height),
        }
    }
}

/// How far a hung one leans, its tip back, in radians.
const LEAN: f32 = 0.35;
/// How far out from the waist's side a hung one hangs, in mm.
const OUT: f32 = 25.0;

/// Its model, throat up along +y from 0, the leather as main, a core's wood
/// as second, fittings as string.
fn build(form: &SheathForm) -> Model {
    let mut model = Model::default();
    match form.hanger {
        Hanger::Frog => frog(&mut model, form.fittings.is_some()),
        _ => sheath(&mut model, form),
    }
    model
}

/// A flat leather body tapering from the throat to the tip, a strap to the
/// belt, and when fitted a locket at the throat and a chape at the tip.
fn sheath(model: &mut Model, form: &SheathForm) {
    let length = f32::from(form.length) * 1.05;
    let wide = match form.hanger {
        Hanger::Scabbard => 28.0,
        _ => 20.0,
    };
    let thick = if form.wood.is_some() { 11.0 } else { 7.0 };
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 0.0), wide, thick),
            (Vec2::new(0.0, -length * 0.8), wide * 0.8, thick * 0.9),
            (Vec2::new(0.0, -length), wide * 0.35, thick * 0.6),
        ],
    );
    // Two bands round the throat where the strap goes.
    for at in [-20.0, -60.0] {
        let band = [(Vec2::new(0.0, at), wide + 2.0, thick + 2.0)];
        model.slab(
            Stuff::Dark,
            &[
                band[0],
                (band[0].0 - Vec2::Y * 8.0, wide + 2.0, thick + 2.0),
            ],
        );
    }
    model.slab(
        Stuff::Leather,
        &[
            (Vec2::new(wide, -40.0), 4.0, 6.0),
            (Vec2::new(wide + 18.0, 30.0), 4.0, 6.0),
        ],
    );
    if form.fittings.is_some() {
        let locket = [(Vec2::new(0.0, 4.0), wide + 3.0, thick + 3.0)];
        model.slab(
            Stuff::String,
            &[locket[0], (Vec2::new(0.0, -45.0), wide + 3.0, thick + 3.0)],
        );
        model.slab(
            Stuff::String,
            &[
                (Vec2::new(0.0, -length * 0.88), wide * 0.68, thick),
                (Vec2::new(0.0, -length - 4.0), wide * 0.38, thick * 0.7),
            ],
        );
    }
}

/// A tab down from the belt with a loop (or a metal ring) at its foot.
fn frog(model: &mut Model, metal: bool) {
    model.slab(
        Stuff::Main,
        &[
            (Vec2::new(0.0, 0.0), 22.0, 4.0),
            (Vec2::new(0.0, -80.0), 18.0, 4.0),
        ],
    );
    let ring = if metal { Stuff::String } else { Stuff::Main };
    let thick = if metal { 5.0 } else { 7.0 };
    model.hoop(ring, Vec3::new(0.0, -105.0, 0.0), 26.0, thick, thick);
}

fn palette(look: &SheathLook) -> Palette {
    let form = look.form;
    let wood = form.wood.unwrap_or(form.leather);
    let fittings = form.fittings.unwrap_or(form.leather);
    let mut palette = Palette::new(form.leather, wood, fittings);
    palette.quality = look.quality;
    palette
}

/// A holder's picture (`Look::Sheath`), lying along its cells.
pub(super) fn sheath_parts(
    look: &SheathLook,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Vec<Part> {
    let model = build(&look.form);
    let palette = palette(look);
    let fit = match look.form.hanger {
        Hanger::Frog => Fit::Even,
        _ => Fit::Long,
    };
    let material = |stuff: Stuff| palette.material(stuff);
    super::ranged::parts(&model, look.cells, fit, material, meshes, materials)
}

/// Every holder among these looks hung from the belt of this body (a taur's
/// upper body's), in millimetres on it: the first at the left hip, the
/// second at the right, throat at the waist, leaning back; each with the
/// weapon in it (`Look::Sheathed`, just after it), as `sheathed.rs` builds it.
pub(super) fn hung_on(layout: &Layout, worn: &[Look]) -> Coloured {
    let body = layout.upper_body().unwrap_or(*layout);
    let spine = body.spine;
    let [x, y, z] = spine.at(spine.waist.along).map(|v| v as f32);
    let half = spine.waist.half.0 as f32;
    let turn = Quat::from_rotation_x(LEAN);
    let mut sides = [1.0, -1.0].into_iter();
    // Where the last holder hung, and what it is, for the weapon after it.
    let mut last: Option<(Vec3, Hanger)> = None;
    let mut pieces = Coloured::new();
    for look in worn {
        let (placed, at) = match look {
            Look::Sheath(sheath) => {
                let Some(side) = sides.next() else {
                    break;
                };
                let at = Vec3::new(x + side * (half + OUT), y, z - 10.0);
                last = Some((at, sheath.form.hanger));
                (holder_pieces(sheath), at)
            }
            Look::Sheathed(weapon) => match last.take() {
                Some((at, hanger)) => (sheathed::sheathed_pieces(weapon, hanger), at),
                None => continue,
            },
            _ => continue,
        };
        for (triangles, material) in placed {
            let moved = triangles
                .into_iter()
                .map(|triangle| triangle.map(|corner| at + turn * corner));
            pieces.push((moved.collect(), material));
        }
    }
    pieces
}

/// A holder's model with its materials, in its own frame.
fn holder_pieces(look: &SheathLook) -> Coloured {
    let palette = palette(look);
    let model = build(&look.form);
    (model::STUFFS.iter().zip(model.triangles))
        .filter(|(_, triangles)| !triangles.is_empty())
        .map(|(&stuff, triangles)| (triangles, palette.material(stuff)))
        .collect()
}

#[cfg(test)]
mod tests;
