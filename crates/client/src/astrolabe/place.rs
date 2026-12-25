//! Standing the Astrolabe on its cells while the inn's ground floor is shown,
//! and showing it lit in sight, sepia from memory, or not at all.

use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use shared::dungeon::Level;
use shared::furniture::{Furniture, Piece};
use shared::hall::GateCode;
use shared::protocol::LevelKind;
use shared::rune::KnownRunes;

use super::crystal::CrystalMaterial;
use super::shape::Shape;
use super::stone::{AstrolabeStone, stone};
use super::{hands, ring, runes, wedge};
use crate::common::{
    Astrolabe, CurrentDungeon, DrawOrigin, DrawnGround, ModelsLitBy, OwnEndgame, Preferences,
};
use crate::dungeon_map::{CELL_SIZE, Shown};

/// The one on the level shown, if any.
#[derive(Resource, Default)]
pub(super) struct Standing(pub(super) Option<Built>);

pub(super) struct Built {
    piece: Piece,
    root: Entity,
    /// Shown in sight, and from memory.
    lit: Entity,
    remembered: Entity,
    pub(super) stone: Handle<AstrolabeStone>,
    pub(super) crystal: Handle<CrystalMaterial>,
    sepia: Handle<StandardMaterial>,
    pub(super) in_sight: bool,
    /// The runes on it, and what they were carved for.
    runes: Vec<Entity>,
    carved: Option<(GateCode, KnownRunes)>,
}

/// The Astrolabe on a level.
fn astrolabe_on(level: &Level) -> Option<Piece> {
    (level.furniture().copied()).find(|piece| piece.furniture == Furniture::Astrolabe)
}

/// Where `piece`'s middle is drawn, and its turn: its front to the way it
/// faces.
fn standing_at(piece: &Piece, origin: DrawOrigin) -> Transform {
    let at = origin.cell(piece.at.0, piece.at.1);
    let (width, height) = (f32::from(piece.size.0), f32::from(piece.size.1));
    let middle = at + (Vec2::new(width, height) - 1.0) / 2.0;
    let (dx, dy) = piece.facing.beside((0, 0));
    Transform::from_translation(Vec3::new(middle.x, 0.0, middle.y) * CELL_SIZE)
        .with_rotation(Quat::from_rotation_y((dx as f32).atan2(dy as f32)))
}

/// The ground under it (`x`, `z`), in world units, for the dark patch there.
pub fn ground(piece: &Piece, origin: DrawOrigin) -> Rect {
    let place = standing_at(piece, origin);
    let half = f32::from(shared::furniture::ASTROLABE_LENGTH) / 2.0 - 0.1;
    let corner = |x, z| (place * (Vec3::new(x, 0.0, z) * CELL_SIZE)).xz();
    Rect::from_corners(corner(-half, wedge::BACK), corner(half, wedge::FRONT))
}

/// When the level changes: stands it there, or takes it away.
#[allow(clippy::too_many_arguments)]
pub(super) fn place(
    (dungeon, heights): (Res<CurrentDungeon>, Res<DrawnGround>),
    (lit_by, preferences): (Res<ModelsLitBy>, Res<Preferences>),
    mut standing: ResMut<Standing>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut stones: ResMut<Assets<AstrolabeStone>>,
    mut crystals: ResMut<Assets<CrystalMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    if !dungeon.is_changed() && !heights.is_changed() {
        return;
    }
    let in_inn = (dungeon.info.as_ref()).is_some_and(|info| info.kind == LevelKind::Inn);
    let wanted = in_inn.then(|| astrolabe_on(&dungeon.level)).flatten();
    if standing.0.as_ref().map(|built| built.piece) == wanted {
        return;
    }
    if let Some(built) = standing.0.take() {
        commands.entity(built.root).despawn();
    }
    let Some(piece) = wanted else {
        return;
    };
    let mut shape = Shape::default();
    wedge::stone(&mut shape);
    hands::build(&mut shape);
    ring::build(&mut shape);
    let stone = stones.add(stone(&lit_by, preferences.graphics.reduce_motion));
    let crystal = crystals.add(CrystalMaterial::default());
    let sepia = plain.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let black = |cull_mode| StandardMaterial {
        base_color: Color::BLACK,
        unlit: true,
        cull_mode,
        ..default()
    };
    let outline = plain.add(black(Some(Face::Front)));
    let glass = plain.add(black(Some(Face::Back)));
    let face = meshes.add(ring::crystal());
    let group = |commands: &mut Commands, root| {
        commands
            .spawn((Transform::default(), Visibility::Hidden, ChildOf(root)))
            .id()
    };
    let root = commands
        .spawn((standing_at(&piece, heights.origin), Visibility::default()))
        .id();
    let (lit, remembered) = (group(&mut commands, root), group(&mut commands, root));
    let hull = meshes.add(wedge::outline().mesh());
    commands.spawn((
        Mesh3d(meshes.add(shape.mesh())),
        MeshMaterial3d(stone.clone()),
        NotShadowCaster,
        ChildOf(lit),
    ));
    commands.spawn((
        Mesh3d(face.clone()),
        MeshMaterial3d(crystal.clone()),
        NotShadowCaster,
        ChildOf(lit),
    ));
    commands.spawn((
        Mesh3d(meshes.add(shape.sepia_mesh())),
        MeshMaterial3d(sepia.clone()),
        NotShadowCaster,
        ChildOf(remembered),
    ));
    commands.spawn((
        Mesh3d(face),
        MeshMaterial3d(glass),
        NotShadowCaster,
        ChildOf(remembered),
    ));
    for of in [lit, remembered] {
        commands.spawn((
            Mesh3d(hull.clone()),
            MeshMaterial3d(outline.clone()),
            NotShadowCaster,
            ChildOf(of),
        ));
    }
    standing.0 = Some(Built {
        piece,
        root,
        lit,
        remembered,
        stone,
        crystal,
        sepia,
        in_sight: false,
        runes: Vec::new(),
        carved: None,
    });
}

/// When sight changes: lit if any of its cells is seen, sepia if any was.
pub(super) fn show(
    (shown, dungeon): (Res<Shown>, Res<CurrentDungeon>),
    mut standing: ResMut<Standing>,
    mut shows: Query<&mut Visibility>,
) {
    if !shown.is_changed() && !standing.is_changed() {
        return;
    }
    let Some(built) = standing.bypass_change_detection().0.as_mut() else {
        return;
    };
    let any = |seen: &dyn Fn(i64, i64) -> bool| built.piece.cells().any(|(x, y)| seen(x, y));
    let in_sight = (shown.sight.as_ref()).is_some_and(|sight| any(&|x, y| sight.is_seen(x, y)));
    let known = any(&|x, y| dungeon.remembered.is_seen(x, y));
    built.in_sight = in_sight;
    for (group, seen) in [
        (built.lit, in_sight),
        (built.remembered, known && !in_sight),
    ] {
        if let Ok(mut visibility) = shows.get_mut(group) {
            visibility.set_if_neq(match seen {
                true => Visibility::Inherited,
                false => Visibility::Hidden,
            });
        }
    }
}

/// When the address or the runes known change: the runes are carved again.
pub(super) fn carve_runes(
    astrolabe: Res<Astrolabe>,
    own: Res<OwnEndgame>,
    mut standing: ResMut<Standing>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let Some(built) = standing.bypass_change_detection().0.as_mut() else {
        return;
    };
    let wanted = astrolabe.code.map(|code| (code, own.runes));
    if built.carved == wanted {
        return;
    }
    for rune in built.runes.drain(..) {
        commands.entity(rune).despawn();
    }
    built.carved = wanted;
    let Some((code, known)) = wanted else {
        return;
    };
    let shape = runes::build(code, known);
    let lit = commands.spawn((
        Mesh3d(meshes.add(shape.mesh())),
        MeshMaterial3d(built.stone.clone()),
        NotShadowCaster,
        ChildOf(built.lit),
    ));
    built.runes.push(lit.id());
    let remembered = commands.spawn((
        Mesh3d(meshes.add(shape.sepia_mesh())),
        MeshMaterial3d(built.sepia.clone()),
        NotShadowCaster,
        ChildOf(built.remembered),
    ));
    built.runes.push(remembered.id());
}

/// Leaving the dungeon view: it goes.
pub(super) fn remove(mut standing: ResMut<Standing>, mut commands: Commands) {
    if let Some(built) = standing.0.take() {
        commands.entity(built.root).despawn();
    }
}
