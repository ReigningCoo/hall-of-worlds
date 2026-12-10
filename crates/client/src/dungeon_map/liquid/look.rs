//! How each liquid looks, as data: one row a liquid, read by `liquid.wesl`
//! (through the surface's `SightMask`). A new liquid is a row here and a
//! surface for its cells.

use bevy::prelude::*;

use super::super::mesh::Surface;

/// Which of the shader's ways of drawing a liquid a look uses. Values match
/// `liquid.wesl`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiquidKind {
    /// Rippling noise moving with the flow, lit by the key light, with glints.
    Water,
    /// Plates of crust with glowing seams, crawling with the flow.
    Lava,
}

impl LiquidKind {
    fn value(self) -> f32 {
        match self {
            Self::Water => 1.0,
            Self::Lava => 2.0,
        }
    }
}

/// One liquid's look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LiquidLook {
    pub kind: LiquidKind,
    /// Its own colour (sRGB): water's body, lava's hottest glow.
    pub colour: [f32; 3],
    /// Its second colour (sRGB): water's troughs, lava's cooled crust.
    pub deep: [f32; 3],
    /// How much of what is under it can't be seen through it (1: none).
    pub opacity: f32,
    /// How fast it moves, as a share of water's speed on the same slope.
    pub flow: f32,
    /// Ripples or plates across a cell.
    pub scale: f32,
    /// How bright its glints are (0: none).
    pub sheen: f32,
    /// How much of its colour shines whatever the light (0: lit as all else).
    pub glow: f32,
    /// How much of the surface is crust (lava; 0 for others).
    pub crust: f32,
}

/// Water: blue-green, mostly see-through, rippling.
pub const WATER: LiquidLook = LiquidLook {
    kind: LiquidKind::Water,
    colour: [0.36, 0.6, 0.74],
    deep: [0.08, 0.2, 0.32],
    opacity: 0.35,
    flow: 1.0,
    scale: 1.6,
    sheen: 0.55,
    glow: 0.0,
    crust: 0.0,
};

/// Lava: dark crust over glowing yellow-orange seams, crawling at a
/// thirty-second of water's speed (owner, 2026-12-09).
pub const LAVA: LiquidLook = LiquidLook {
    kind: LiquidKind::Lava,
    colour: [1.0, 0.62, 0.12],
    deep: [0.16, 0.07, 0.05],
    opacity: 1.0,
    flow: 1.0 / 32.0,
    scale: 1.7,
    sheen: 0.0,
    glow: 1.0,
    crust: 0.78,
};

/// The look a surface is drawn with, if it is a liquid's.
pub fn look_of(surface: Surface) -> Option<LiquidLook> {
    match surface {
        Surface::Water => Some(WATER),
        Surface::Lava => Some(LAVA),
        _ => None,
    }
}

impl LiquidLook {
    /// The look as the shader takes it: kind, flow, scale and sheen; the
    /// colour (linear) and glow; the second colour (linear) and crust.
    pub fn uniforms(&self) -> [Vec4; 3] {
        let linear = |[r, g, b]: [f32; 3]| Color::srgb(r, g, b).to_linear();
        let colour = linear(self.colour);
        let deep = linear(self.deep);
        [
            Vec4::new(self.kind.value(), self.flow, self.scale, self.sheen),
            Vec4::new(colour.red, colour.green, colour.blue, self.glow),
            Vec4::new(deep.red, deep.green, deep.blue, self.crust),
        ]
    }
}
