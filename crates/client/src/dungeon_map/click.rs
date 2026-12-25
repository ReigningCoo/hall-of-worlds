//! Clicks on cells and doors.

use bevy::prelude::*;
use shared::dungeon::Cell;
use shared::protocol::{ClientMessage, DevMob, DevMobTool};
use shared::spot::Spot;

use super::Shown;
use super::ground_hit::Ground;
use super::herbs::PickPlant;
use super::inn_way_click::InnWayClicked;
use crate::common::{
    AimedAt, ClickMode, CreateMobOrder, CurrentDungeon, DoorSigns, DrawnGround, FurnitureClicked,
    HallBend, HoveredBag, MapPosition, PointerPosition, ShotAim, UseAstrolabe,
};
use crate::connection::ToServer;
use crate::player::{Player, TravelTo};
use crate::traps::{KnownTraps, SafetyClicked, TrapAim, TrapPicked};
use crate::view3d::{ClickedToken, ViewCamera};

/// A left click on a seen (or remembered) walkable cell sends the player
/// travelling there, to pick what grows on it if it is ready (`PickPlant`).
/// Clicks on clickable tokens are left to `site`; so is using
/// stairs, by arriving on their cell. In Teleport Mode it asks the server to teleport
/// the player there, and in Change Cell Mode it changes the cell (floor, wall,
/// door, window, and round again) to try walls out (dev tools); in Mob Mode it
/// puts a mob made to order there, and in Furniture Mode or Bench Mode it says
/// which cell was clicked (`FurnitureClicked`), for Place Furniture's or
/// Create Crafting Bench's panel. A click on
/// a crafting bench is `BenchClicked`, one on the Astrolabe `UseAstrolabe`. In the Hall, a click on a hidden way
/// into the inn goes there and through (`InnWayClicked`). While choosing where
/// to shoot (`ShotAim`), the ground clicked is the spot (`AimedAt`) instead;
/// while choosing for Disarm Trap or Set Trap (`traps::TrapAim`), the cell
/// is `TrapPicked`. A known safety clicked is `SafetyClicked`.
#[allow(clippy::too_many_arguments)]
pub(super) fn pick_on_click(
    mouse: Res<ButtonInput<MouseButton>>,
    (mode, mut aim, mut aimed): (Res<ClickMode>, ResMut<ShotAim>, MessageWriter<AimedAt>),
    clicked: Res<ClickedToken>,
    pointer: Res<PointerPosition>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    dungeon: Res<CurrentDungeon>,
    shown: Res<Shown>,
    bag: Res<HoveredBag>,
    order: Res<CreateMobOrder>,
    (heights, bend, signs): (Res<DrawnGround>, Res<HallBend>, Res<DoorSigns>),
    player: Single<&MapPosition, With<Player>>,
    (mut travel, mut pick): (MessageWriter<TravelTo>, MessageWriter<PickPlant>),
    (mut door_clicked, mut bench_clicked, mut use_astrolabe): (
        MessageWriter<DoorClicked>,
        MessageWriter<BenchClicked>,
        MessageWriter<UseAstrolabe>,
    ),
    mut to_server: MessageWriter<ToServer>,
    (mut furniture, mut inn_way): (
        MessageWriter<FurnitureClicked>,
        MessageWriter<InnWayClicked>,
    ),
    (known, mut trap_aim, mut picked, mut safety): Traps,
) {
    if !mouse.just_pressed(MouseButton::Left) || clicked.0.is_some() {
        return;
    }
    let Some(cursor) = pointer.0 else {
        return;
    };
    let (camera, camera_transform) = *camera;
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor) else {
        return;
    };
    // In the Hall, into the straight walkway under the bent one drawn.
    let ray = bend.unbend_ray(ray, super::CELL_SIZE, 0.0);
    let ground = Ground(Some(&heights));
    // Ranged Attack with no target: the spot to shoot at.
    if aim.0 && *mode == ClickMode::Normal {
        if let Some((_, point, _)) = ground.hit(ray) {
            aimed.write(AimedAt(super::spot_of(ground.origin(), point)));
        }
        aim.0 = false;
        return;
    }
    // Disarm Trap or Set Trap choosing: the cell clicked (`traps`).
    if trap_aim.0 && *mode == ClickMode::Normal {
        if let Some((x, y)) = super::picking::floor_cell(ray, ground) {
            picked.write(TrapPicked { x, y });
        }
        trap_aim.0 = false;
        return;
    }
    // Left to `ground`.
    if bag.0.is_some() && *mode == ClickMode::Normal {
        return;
    }
    // Dev tools: Mob Mode puts the mob Create Mob has set up on the cell.
    if *mode == ClickMode::PlaceMob {
        if let Some((x, y)) = super::picking::floor_cell(ray, ground) {
            let mob = DevMob { x, y, ..order.0 };
            to_server.write(ToServer(ClientMessage::DevMobs(DevMobTool::Create(mob))));
        }
        return;
    }
    if matches!(
        *mode,
        ClickMode::PlaceFurniture | ClickMode::PlaceBench | ClickMode::PlaceOwn
    ) {
        if let Some((x, y)) = super::picking::floor_cell(ray, ground) {
            furniture.write(FurnitureClicked { x, y });
        }
        return;
    }
    if *mode == ClickMode::ChangeCell {
        if let Some((x, y)) = super::picking::floor_cell(ray, ground) {
            let cell = match dungeon.level.cell(x, y) {
                Cell::Floor => Cell::Wall,
                Cell::Wall => Cell::Door,
                Cell::Door => Cell::Window,
                _ => Cell::Floor,
            };
            to_server.write(ToServer(ClientMessage::DevSetCell { x, y, cell }));
        }
        return;
    }
    // A known safety or puzzle part: worked by `traps`, walking up first.
    let traps = (&*known, &dungeon.level, &dungeon.remembered);
    if *mode == ClickMode::Normal
        && let Some(((x, y), part)) =
            super::traps::picking::safety_clicked(ray, traps, &shown.solid_faces, ground)
    {
        safety.write(SafetyClicked { x, y, part });
        return;
    }
    let (buildings, walls) = (&dungeon.buildings, &shown.solid_faces);
    let door = super::picking::door_under(ray, &signs, buildings, walls, ground);
    if let Some(building) = door
        && *mode != ClickMode::Teleport
    {
        door_clicked.write(DoorClicked { building });
        return;
    }
    // A crafting bench: left to `crafting_bench`, which walks up to it.
    let (level, seen, walls) = (&dungeon.level, &dungeon.remembered, &shown.solid_faces);
    let bench = super::bench_picking::bench_clicked(ray, level, seen, walls, ground);
    if let Some(piece) = bench
        && *mode != ClickMode::Teleport
    {
        bench_clicked.write(BenchClicked { piece });
        return;
    }
    // The Astrolabe: left to `astrolabe`, the same way.
    let astrolabe = super::bench_picking::astrolabe_clicked(ray, level, seen, walls, ground);
    if astrolabe.is_some() && *mode != ClickMode::Teleport {
        use_astrolabe.write(UseAstrolabe);
        return;
    }
    // In the Hall, a hidden way into the inn: to the tile in front, to step
    // through on arriving (`site`).
    if *mode != ClickMode::Teleport
        && let Some((x, y)) = super::inn_way_click::inn_way_front(ray, &dungeon)
    {
        inn_way.write(InnWayClicked { x, y });
        travel.write(TravelTo { x, y });
        return;
    }
    let front = door.and_then(|id| dungeon.buildings.iter().find(|b| b.id == id));
    let front = front.map(|b| (b.door.0 + b.faces.0, b.door.1 + b.faces.1));
    // Beside a standing tree the player asked for the tree, not what grows there.
    let mut by_tree = false;
    let picked = front
        .or_else(|| super::gate_picking::gate_clicked(ray, level, seen, walls, ground))
        .or_else(|| super::fruit_picking::fruit_clicked(ray, level, seen, walls, ground))
        .or_else(|| {
            // A standing tree's cell can't be walked onto: beside it instead.
            let tree = super::tree_picking::tree_clicked(ray, level, seen, walls, ground)?;
            match level.is_walkable(tree.0, tree.1) || *mode == ClickMode::Teleport {
                true => Some(tree),
                false => {
                    by_tree = true;
                    super::herbs::beside_trunk(&dungeon, &player, tree)
                }
            }
        })
        .or_else(|| super::picking::pick(ray, level, seen, walls, ground));
    if let Some((x, y)) = picked {
        // Dev tools: Teleport Mode jumps there instead (through walls), if the
        // server allows it.
        if *mode == ClickMode::Teleport {
            // On a level, to the cell's middle, in units.
            let Spot { x, y } = Spot::middle_of((x, y));
            to_server.write(ToServer(ClientMessage::DevTeleport { x, y }));
        } else {
            travel.write(TravelTo { x, y });
            if !by_tree {
                pick.write(PickPlant { x, y });
            }
        }
    }
}

/// The known traps, and choosing for them: `TrapAim` on makes the next
/// click `TrapPicked`; a safety clicked is `SafetyClicked`.
type Traps<'w> = (
    Res<'w, KnownTraps>,
    ResMut<'w, TrapAim>,
    MessageWriter<'w, TrapPicked>,
    MessageWriter<'w, SafetyClicked>,
);

/// A crafting bench (or a tool on it) was clicked or tapped: for
/// `crafting_bench`, which walks up to it and opens its panel.
#[derive(Message, Clone, Copy, Debug)]
pub struct BenchClicked {
    pub piece: shared::furniture::Piece,
}

/// A town building's door was clicked: for `shop`, which decides what that means.
#[derive(Message, Clone, Copy, Debug)]
pub struct DoorClicked {
    /// Its `BuildingLook::id`.
    pub building: u16,
}
