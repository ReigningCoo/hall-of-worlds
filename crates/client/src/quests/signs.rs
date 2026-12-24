//! The markers in the 3D view: a flat "!" or "?" in its colour, ringed in
//! black (`sign_mesh`), over what it marks, always facing the camera and drawn
//! over everything (`on_top`). Sized in the world, so they grow and shrink with
//! zoom, but never smaller than `MIN_PIXELS` on screen.
//!
//! They are placed after transforms are worked out, from the camera's own
//! transform for this frame, writing their `GlobalTransform` themselves: so
//! they never trail a frame behind the camera as it turns.

use bevy::camera::visibility::{NoFrustumCulling, VisibilitySystems};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;

use super::anchors::{
    Anchor, MarkOver, Tokens, boss_anchors, door_anchors, find_anchors, gate_anchors, inn_anchors,
    poi_anchors,
};
use super::on_top::{OnTopMaterial, on_top};
use super::sign_mesh::sign_mesh;
use super::{BossMarks, DoorMarkers, FindMarks, GateQuests, InnMarks, MarkLook, QuestPois};
use crate::common::{CurrentDungeon, DoorSigns, DrawnGround, GameView, HallBend, Other, Portal};
use crate::dungeon_map::CELL_SIZE;
use crate::view3d::{TOKEN_DIAMETER, ViewCamera};

/// How tall a sign is, in the world: three quarters of a token.
const SIZE: f32 = TOKEN_DIAMETER * 0.75;
/// The least a sign is tall on screen, in logical pixels, however far out.
const MIN_PIXELS: f32 = 12.0;

/// A marker: what it is over and how it looks.
#[derive(Component)]
pub(super) struct OverMark(MarkOver, MarkLook);

/// Places the markers after transforms are worked out, and before what is seen
/// is worked out from them.
pub(super) fn add_systems(app: &mut App) {
    app.add_systems(
        PostUpdate,
        show_marks
            .after(TransformSystems::Propagate)
            .before(VisibilitySystems::CheckVisibility),
    );
}

/// The sign's material and a mesh for each look, made when first needed.
#[derive(Default)]
pub(super) struct SignAssets {
    material: Option<Handle<OnTopMaterial>>,
    meshes: HashMap<MarkLook, Handle<Mesh>>,
}

type ViewEye<'w, 's> = Single<
    'w,
    's,
    (
        &'static Camera,
        &'static Projection,
        &'static GlobalTransform,
    ),
    (With<ViewCamera>, Without<OverMark>),
>;

/// Places a marker over everything with one in view, and takes away the rest.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_marks(
    view: Res<State<GameView>>,
    (dungeon, ground, bend): (Res<CurrentDungeon>, Res<DrawnGround>, Res<HallBend>),
    (doors, gates, pois): (Res<DoorMarkers>, Res<GateQuests>, Res<QuestPois>),
    (bosses, finds, inn, mut signs): (
        Res<BossMarks>,
        Res<FindMarks>,
        Res<InnMarks>,
        ResMut<DoorSigns>,
    ),
    camera: ViewEye,
    tokens: Tokens,
    (portals, others): (Query<&Portal>, Query<&Other>),
    mut marks: Query<(Entity, &OverMark, &mut Transform, &mut GlobalTransform)>,
    (mut assets, mut meshes, mut materials): (
        Local<SignAssets>,
        ResMut<Assets<Mesh>>,
        ResMut<Assets<OnTopMaterial>>,
    ),
    mut commands: Commands,
) {
    let anchors: Vec<Anchor> = match view.get() {
        GameView::Dungeon => {
            let mut all = door_anchors(&dungeon, &ground, &doors);
            all.extend(gate_anchors(&dungeon, &gates));
            all.extend(find_anchors(&finds, &ground));
            // Placed by cell, so moved with the Hall's bend; tokens already are.
            for (_, at, _) in &mut all {
                *at = bend.shift(*at, CELL_SIZE);
            }
            all.extend(boss_anchors(&bosses, &tokens, &others));
            all.extend(inn_anchors(&inn, &tokens, &others));
            all
        }
        GameView::WorldMap => poi_anchors(&pois, &tokens, &portals),
        _ => Vec::new(),
    };
    let (camera, projection, eye) = *camera;
    let mut over_doors = Vec::new();
    let mut placed: Vec<(MarkOver, MarkLook, Transform)> = (anchors.into_iter())
        .map(|(over, at, look)| (over, look, place(camera, projection, eye, at)))
        .inspect(|(over, _, at)| {
            if let MarkOver::Door(building) = over {
                over_doors.push((*building, *at));
            }
        })
        .collect();
    signs.0 = over_doors;
    for (entity, mark, mut transform, mut global) in &mut marks {
        let same = (placed.iter()).position(|(over, look, _)| (*over, *look) == (mark.0, mark.1));
        match same {
            Some(index) => {
                *transform = placed.swap_remove(index).2;
                *global = GlobalTransform::from(*transform);
            }
            None => commands.entity(entity).despawn(),
        }
    }
    for (over, look, transform) in placed {
        let material = (assets.material)
            .get_or_insert_with(|| materials.add(on_top()))
            .clone();
        let mesh = (assets.meshes.entry(look))
            .or_insert_with(|| meshes.add(sign_mesh(look)))
            .clone();
        commands.spawn((
            OverMark(over, look),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            transform,
            GlobalTransform::from(transform),
            NoFrustumCulling,
            Pickable::IGNORE,
        ));
    }
}

/// A sign's foot on `at`, facing the camera, as tall as `SIZE` or `MIN_PIXELS`
/// on screen, whichever is more.
fn place(camera: &Camera, projection: &Projection, eye: &GlobalTransform, at: Vec3) -> Transform {
    let mut size = SIZE;
    let screen = camera.logical_viewport_size().map_or(0.0, |size| size.y);
    if let Projection::Perspective(perspective) = projection {
        let depth = (at - eye.translation()).dot(*eye.forward()).max(1.0);
        let world_tall = 2.0 * depth * (perspective.fov / 2.0).tan();
        if screen > 0.0 {
            size = size.max(MIN_PIXELS * world_tall / screen);
        }
    }
    Transform {
        translation: at,
        rotation: eye.rotation(),
        scale: Vec3::splat(size),
    }
}
