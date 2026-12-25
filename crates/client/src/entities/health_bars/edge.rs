//! A health bar's edge: plain black for most, and for a boss, black, rough
//! metal and black (owner), drawn in the bar's border by
//! `assets/shaders/boss_edge.wesl` in its rank's metal.

use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use shared::mob::BossRank;

/// The solid border round a bar, in pixels, so it stands out from the ground
/// (owner, 2026-12-23): outside its coloured part, which stays the same size.
pub(super) const PLAIN: f32 = 2.0;
/// A boss's (owner): 2 of black, 3 of metal and 1 of black, from the outside
/// in, as `WIDTH`, `BEGINS` and `ENDS` in the shader.
const BOSS: f32 = 6.0;

/// Someone known to be a boss, for as long as they are seen.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::entities) struct Ranked(pub BossRank);

/// How wide a bar's edge is, for one of `rank` if any.
pub(in crate::entities) fn width(rank: Option<&Ranked>) -> f32 {
    match rank {
        Some(_) => BOSS,
        None => PLAIN,
    }
}

/// The metal of a rank's edge.
fn metal(rank: BossRank) -> Color {
    match rank {
        BossRank::Silver => Color::srgb(0.86, 0.88, 0.92),
    }
}

/// Order matches `struct Edge` in the shader.
#[derive(ShaderType, Clone, Copy, Debug)]
struct EdgeParams {
    metal: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(in crate::entities) struct BossEdgeMaterial {
    #[uniform(0)]
    params: EdgeParams,
}

impl UiMaterial for BossEdgeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/boss_edge.wesl".into()
    }
}

/// The silver edge, one for every bar that has it.
#[derive(Resource)]
pub(in crate::entities) struct BossEdges {
    silver: Handle<BossEdgeMaterial>,
}

impl BossEdges {
    /// The edge of a bar for one of `rank`, as a child of the bar over its
    /// border.
    pub(super) fn edge(&self, rank: BossRank) -> impl Bundle {
        let material = match rank {
            BossRank::Silver => self.silver.clone(),
        };
        (
            Node {
                position_type: PositionType::Absolute,
                // Placed from inside the bar's border: out over it.
                left: px(-BOSS),
                top: px(-BOSS),
                right: px(-BOSS),
                bottom: px(-BOSS),
                border: UiRect::all(px(BOSS)),
                ..default()
            },
            MaterialNode(material),
        )
    }
}

pub(in crate::entities) fn make_boss_edges(
    mut materials: ResMut<Assets<BossEdgeMaterial>>,
    mut commands: Commands,
) {
    let mut made = |rank| {
        materials.add(BossEdgeMaterial {
            params: EdgeParams {
                metal: metal(rank).to_linear().to_vec4(),
            },
        })
    };
    let silver = made(BossRank::Silver);
    commands.insert_resource(BossEdges { silver });
}
