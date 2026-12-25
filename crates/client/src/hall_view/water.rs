//! The gates' water material: the standard one with its picture sliding down
//! by the shader's own clock (`assets/shaders/gate_water.wesl`, Bevy's globals),
//! so the material changes only when the sliding starts or stops, or how much
//! of a broken gate's is there sets off or arrives. Changing a
//! material every frame made the web build make new buffers every frame.

use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

use super::ease::Ease;

/// How fast the water runs down, in pictures a second: a whole number of
/// pictures in the hour Bevy's clock wraps at, so it never jumps.
const FLOW: f32 = 0.6;

/// How often a dark gate's sputtering comes and goes, in times a second: slow,
/// never a flicker, and whole in the hour as `FLOW` is.
const SPUTTER: f32 = 0.25;

/// A gate's water.
pub type GateWaterMaterial = ExtendedMaterial<StandardMaterial, Sliding>;

/// Order matches `struct Sliding` in the shader; a whole `vec4`, as WebGL 2
/// wants uniforms in multiples of 16 bytes.
#[derive(ShaderType, Clone, Copy, Debug, PartialEq)]
struct SlideParams {
    /// `x`: pictures a second (0 still), `y`: 1 where it sputters and 0 where
    /// it trickles, `z`: how often it sputters (0 still); the rest unused.
    params: Vec4,
    /// How much of it is there, 0 to 1 (`Ease::uniform`).
    fill: Vec4,
}

/// The picture sliding down, or still, and how much of it is there.
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone, PartialEq)]
pub struct Sliding {
    #[uniform(100)]
    params: SlideParams,
}

impl Default for Sliding {
    /// All of it, still.
    fn default() -> Self {
        Self {
            params: SlideParams {
                params: Vec4::ZERO,
                fill: Ease::still(1.0).uniform(),
            },
        }
    }
}

impl Sliding {
    /// A broken gate's, `fill` of it there: trickling, or `sputtering` (still
    /// under Reduce Motion).
    pub(super) fn broken(fill: Ease, running: bool, sputtering: bool, still: bool) -> Self {
        let mut water = Self::default();
        water.set_running(running);
        water.params.params.y = if sputtering { 1.0 } else { 0.0 };
        water.params.params.z = if still { 0.0 } else { SPUTTER };
        water.params.fill = fill.uniform();
        water
    }

    pub(super) fn running(&self) -> bool {
        self.params.params.x != 0.0
    }

    pub(super) fn set_running(&mut self, running: bool) {
        self.params.params.x = if running { FLOW } else { 0.0 };
    }
}

impl MaterialExtension for Sliding {
    fn fragment_shader() -> ShaderRef {
        "shaders/gate_water.wesl".into()
    }
}
