//! Whole cells in the scene (radiance cascades plan PR 5): those under the
//! sky, marked so rays from under a roof take the sky's light where they
//! meet them (`cascade.wesl`), and cells glowing all over (lava,
//! `dungeon_map::GlowingCells`) as areas of light. One mesh, coloured by its
//! vertices: the sky's cells with alpha `SKY_ALPHA` and no light, glowing
//! cells with their light and alpha 1, as walls block.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;
use shared::dungeon::Level;

use super::SCENE_LAYER;
use super::tuning::Tuning;
use crate::common::{CurrentDungeon, DrawOrigin, DrawnGround};
use crate::dungeon_map::CELL_SIZE;
use crate::dungeon_map::radiance_floors::{Daylight, GlowingCells};

/// A sky cell's alpha in the scene: between open floor (0) and what blocks
/// (over 0.5). `things.wesl` lists them all, and `seed.wesl` knows it too.
const SKY_ALPHA: f32 = 0.25;

/// How strongly a glowing cell shines, against its colour: a place beside a
/// long edge of it sees it over half its rays.
const GLOW_STRENGTH: f32 = 1.2;

/// Behind the walls (0) and the discs (1).
const SKY_DEPTH: f32 = -0.5;
const GLOW_DEPTH: f32 = -0.25;

/// Draws a mesh's vertex colours as they are, alpha included (a
/// `ColorMaterial` drawn opaque writes alpha 1).
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug, Default)]
pub(super) struct AreaMaterial {}

impl Material2d for AreaMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/radiance/area.wesl".into()
    }
}

/// The areas' mesh and what it was built for.
#[derive(Resource)]
pub(super) struct AreaShape {
    mesh: Handle<Mesh>,
    built_for: Option<(DrawOrigin, bool, bool, bool)>,
}

/// Spawns the areas' entity in the scene.
pub(super) fn spawn_areas(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<AreaMaterial>,
) {
    let mesh = meshes.add(Rectangle::new(0.0, 0.0));
    commands.spawn((
        Mesh2d(mesh.clone()),
        MeshMaterial2d(materials.add(AreaMaterial::default())),
        Transform::default(),
        RenderLayers::layer(SCENE_LAYER),
    ));
    commands.insert_resource(AreaShape {
        mesh,
        built_for: None,
    });
}

/// Builds the mesh again when the level, the drawing origin, whether it is
/// a town or in the open air, its glowing cells or 8-bit light change.
pub(super) fn rebuild_areas(
    (dungeon, heights, tuning): (Res<CurrentDungeon>, Res<DrawnGround>, Res<Tuning>),
    (daylight, glowing): (Res<Daylight>, Res<GlowingCells>),
    mut shape: ResMut<AreaShape>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let wanted = Some((
        heights.origin,
        daylight.town,
        daylight.open_air,
        tuning.packed,
    ));
    if shape.built_for == wanted && !dungeon.is_changed() && !glowing.is_changed() {
        return;
    }
    shape.built_for = wanted;
    let mesh = area_mesh(
        &dungeon.level,
        heights.origin,
        (&daylight, &glowing),
        tuning.packed,
    );
    if let Some(mut stored) = meshes.get_mut(&shape.mesh) {
        *stored = mesh;
    }
}

/// Rectangles of cells, each row's runs of sky joined, and the glowing
/// cells one by one, their light squeezed into 8 bits when `packed`
/// (`packing.wesl`'s `pack`).
fn area_mesh(
    level: &Level,
    origin: DrawOrigin,
    (daylight, glowing): (&Daylight, &GlowingCells),
    packed: bool,
) -> Mesh {
    let mut quads = Quads::default();
    let sky = [0.0, 0.0, 0.0, SKY_ALPHA];
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        let mut x = min_x;
        while x < min_x + width {
            if !daylight.under_sky(level, x, y) {
                x += 1;
                continue;
            }
            let start = x;
            while x < min_x + width && daylight.under_sky(level, x, y) {
                x += 1;
            }
            quads.cells(origin, (start, x - 1), y, SKY_DEPTH, sky);
        }
    }
    for &((x, y), colour) in &glowing.0 {
        let mut light = colour * GLOW_STRENGTH;
        if packed {
            light /= light + Vec3::ONE;
        }
        let light = light.extend(1.0).to_array();
        quads.cells(origin, (x, x), y, GLOW_DEPTH, light);
    }
    quads.mesh()
}

/// Rectangles gathered into one mesh.
#[derive(Default)]
struct Quads {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Quads {
    /// Cells `first` to `last` of row `y`, whole.
    fn cells(
        &mut self,
        origin: DrawOrigin,
        (first, last): (i64, i64),
        y: i64,
        depth: f32,
        colour: [f32; 4],
    ) {
        let half = Vec2::splat(CELL_SIZE / 2.0);
        let a = origin.cell(first, y) * CELL_SIZE - half;
        let b = origin.cell(last, y) * CELL_SIZE + half;
        let at = self.positions.len() as u32;
        for (px, pz) in [(a.x, a.y), (b.x, a.y), (b.x, b.y), (a.x, b.y)] {
            self.positions.push([px, -pz, depth]);
            self.colours.push(colour);
        }
        self.indices.extend([0, 2, 1, 0, 3, 2].map(|i| at + i));
    }

    fn mesh(self) -> Mesh {
        let count = self.positions.len();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; count])
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}
