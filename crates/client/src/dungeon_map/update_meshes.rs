//! Building the meshes again when anyone who sees moves. Their vertex
//! colours hold only each surface's tint and shading: radiance cascades
//! (`radiance`) light everything in sites, and the Hall of Worlds has its own
//! even light.

use bevy::platform::time::Instant;
use bevy::prelude::*;
use shared::dungeon::Sight;
use shared::facing::{Field, Heading};
use shared::protocol::LevelKind;

use super::daylight::TownLights;
use super::door_swing::DoorSwings;
use super::mesh::{LightGrid, View, build_posed};
use super::other_floors::own_stack;
use super::put_meshes::put_meshes;
use super::sight_lines::SightLines;
use super::theme::Theme;
use super::viewers;
use super::wild_ground::Wild;
use super::{MemoryPart, SeeThroughPart, Shown, SolidPart, StairsThroughPart};
use crate::common::{
    CurrentDungeon, DrawnGround, HallBend, MapPosition, OtherLevels, PlayerCone, Preferences,
    Remembered, SharesSight, ViewStats,
};
use crate::player::Player;
use crate::view3d::ViewCamera;

/// The Hall of Worlds' own light, everywhere in it.
const HALL_LIGHT: f32 = 0.85;
/// Everywhere else the vertices hold only their tint: radiance brings the
/// light (`with_ambient` of this is 1).
const TINT_ONLY: f32 = 1.0;
/// When anyone who sees moves, the level changes, or the camera moves
/// (turning, zooming or following the player): works out what is seen (and
/// so remembered from now on), and rebuilds the meshes.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn update_meshes(
    mut dungeon: ResMut<CurrentDungeon>,
    player: Single<Ref<MapPosition>, With<Player>>,
    sharers: Query<Ref<MapPosition>, (With<SharesSight>, Without<Player>)>,
    camera: Single<&Transform, With<ViewCamera>>,
    mut solid: Query<
        (&SolidPart, &Mesh3d, &mut Visibility),
        (Without<SeeThroughPart>, Without<MemoryPart>),
    >,
    mut memory: Query<
        (&MemoryPart, &Mesh3d, &mut Visibility),
        (Without<SeeThroughPart>, Without<SolidPart>),
    >,
    see_through: Single<(&Mesh3d, &mut Visibility), With<SeeThroughPart>>,
    mut stairs_through: Query<
        (&StairsThroughPart, &Mesh3d, &mut Visibility),
        (
            Without<SeeThroughPart>,
            Without<SolidPart>,
            Without<MemoryPart>,
        ),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stats: ResMut<ViewStats>,
    mut shown: ResMut<Shown>,
    // The camera position last built for.
    mut built_for: Local<Option<Vec3>>,
    // What the viewers saw when last worked out, kept while only the camera
    // moves.
    mut seen: Local<Option<(Vec<View>, Sight)>>,
    // Together, as Bevy limits how many things a system can ask for.
    // With the settings: whether remembered places show, as last built.
    (preferences, mut settings_seen, swings, others): (
        Res<Preferences>,
        Local<Option<bool>>,
        Res<DoorSwings>,
        Res<OtherLevels>,
    ),
    // With the player's field of view, and the way it faced when last worked out.
    (town_lights, lines, mut lines_seen, (heights, bend), cone, mut cone_seen): (
        Res<TownLights>,
        Res<SightLines>,
        Local<u64>,
        (Res<DrawnGround>, Res<HallBend>),
        Res<PlayerCone>,
        Local<Option<(Heading, Field)>>,
    ),
) {
    let camera = bend.unshift(camera.translation, super::CELL_SIZE);
    let settings = preferences.graphics.remembered != Remembered::Hide;
    let facing = cone.0.map(|cone| (cone.heading, cone.field));
    let turned = *cone_seen != facing;
    *cone_seen = facing;
    let looked_again = dungeon.is_changed()
        || turned
        || player.is_changed()
        || sharers.iter().any(|position| position.is_changed());
    let changed = *built_for != Some(camera)
        || looked_again
        || town_lights.is_changed()
        || heights.is_changed()
        || bend.is_changed()
        || swings.is_changed()
        || others.is_changed()
        || *lines_seen != lines.changes
        || *settings_seen != Some(settings);
    if !changed {
        return;
    }
    *built_for = Some(camera);
    *lines_seen = lines.changes;
    *settings_seen = Some(settings);

    let start = Instant::now();
    let level = &dungeon.level;
    if looked_again || seen.is_none() {
        let player_at = (player.x, player.y);
        let sharing = sharers.iter().map(|position| (position.x, position.y));
        let (views, sight) = viewers::views(level, player_at, facing, sharing);
        *seen = Some((views, sight));
        shown.looks += 1;
    }
    let Some((views, sight)) = &*seen else {
        return;
    };
    // Drawn as in sight: what the game's sight says, and anything the real
    // lines reach into, which can be a little more. The mask cuts them to shape.
    let mut drawn = sight.clone();
    // Each viewer sees what its own lines reach too, or a wall they reach would
    // be drawn as memory, which the mask hides inside its edge.
    let views: Vec<View> = views
        .iter()
        .enumerate()
        .map(|(i, view)| {
            let mut sight = view.sight.clone();
            if let Some(touched) = lines.touched_by.get(i) {
                super::sight_lines::add_cells(level, touched, &mut sight);
            }
            View {
                cell: view.cell,
                sight,
            }
        })
        .collect();
    // The Hall of Worlds has no sky, and gives its own even light.
    let in_hall = dungeon
        .info
        .as_ref()
        .is_some_and(|i| matches!(i.kind, LevelKind::Hall { .. }));
    // What needs a remembered copy for the mask to show: drawn as in sight, but
    // not all of it is. None in the Hall: the mask is off there (`pictures`), so
    // a sepia copy would fight the lit cell; its cone's edge goes by whole cells.
    let mut cut = Sight::new(level);
    // What is in sight is remembered from now on (only cells the server has
    // sent: the rest are wall here until it does). Not a change that needs
    // anything redrawn, so it doesn't mark the level changed.
    let mut remembered = dungeon.remembered.clone();
    let (min_x, min_y, width, height) = level.bounds();
    for y in min_y..min_y + height {
        for x in min_x..min_x + width {
            if lines.touched.as_ref().is_some_and(|t| t.is_seen(x, y)) {
                drawn.insert(x, y);
            }
            if !in_hall
                && drawn.is_seen(x, y)
                && (lines.crossed.as_ref().is_some_and(|c| c.is_seen(x, y))
                    || lines.touched.as_ref().is_none_or(|t| !t.is_seen(x, y)))
            {
                cut.insert(x, y);
            }
            if drawn.is_seen(x, y) && dungeon.known.is_seen(x, y) {
                remembered.insert(x, y);
            }
        }
    }
    let light = LightGrid::filled(
        level,
        Vec3::splat(if in_hall { HALL_LIGHT } else { TINT_ONLY }),
    );
    let theme = Theme::of_level(dungeon.info.as_ref().map(|info| info.kind));
    let looks = (
        &dungeon.buildings[..],
        &town_lights.0,
        &dungeon.fields[..],
        &dungeon.walls[..],
    );
    let (below, above) = own_stack(dungeon.info.as_ref(), &others);
    let seen_now = (&views[..], &drawn, &remembered, &cut);
    let wild = Wild {
        wilderness: dungeon.is_wilderness(),
        heights: &heights,
    };
    let (stairs, wild) = (&dungeon.stairs, Some(wild));
    let mut built = build_posed(
        level,
        seen_now,
        &light,
        stairs,
        looks,
        (camera, theme.shape, below, true, above),
        wild,
        &swings.drawn,
    );
    built.bend(&bend);
    shown.sight = Some(sight.clone());
    dungeon.bypass_change_detection().remembered = remembered;
    (shown.solid_faces, shown.outlined) = (built.solid_faces, Some(built.outlined));
    shown.mills = built.mills;

    let solid = solid
        .iter_mut()
        .map(|(part, mesh, shown)| (part.0.index(), mesh, shown));
    put_meshes(&mut meshes, built.solid, &built.has_solid, true, solid);
    let memory = memory
        .iter_mut()
        .map(|(part, mesh, shown)| (part.0.index(), mesh, shown));
    // In the Hall too, where the whole stretch is remembered (`site::hall`),
    // so the gates never hang over black outside the player's cone.
    put_meshes(
        &mut meshes,
        built.memory,
        &built.has_memory,
        settings,
        memory,
    );
    let through = stairs_through.iter_mut();
    let through = through.map(|(part, mesh, shown)| (part.0.index(), mesh, shown));
    put_meshes(
        &mut meshes,
        built.stairs_through,
        &built.has_stairs_through,
        true,
        through,
    );
    let (see_through_mesh, mut see_through_visibility) = see_through.into_inner();
    see_through_visibility.set_if_neq(if built.has_see_through {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if built.has_see_through
        && let Some(mut stored) = meshes.get_mut(&see_through_mesh.0)
    {
        *stored = built.see_through;
    }
    let ms = start.elapsed().as_secs_f32() * 1000.0;
    let place = dungeon.describe();
    let at_door = (dungeon.door_facing(player.x, player.y)).map_or(String::new(), |b| {
        format!(", at the door of: {}", b.kind.name())
    });
    let outlines = lines.cost_ms;
    stats.summary =
        format!("{place}{at_door}: sight and meshes {ms:.2} ms, lines {outlines:.2} ms");
}
