//! Making a bag's parts, and keeping the list up to date.

use crate::common::{DrawOrigin, GroundShade};
use bevy::prelude::*;
use shared::ground::Load;
use shared::spot::Spot;

use super::bag::{Size, size_of};
use super::{
    Bag, BagAssets, BagPart, Bags, GLINT_SCALE, OfBag, Sparkle, Star, in_cells, sparkle_scale,
    sparkle_up,
};
use crate::dungeon_map::CELL_SIZE;

/// A number from where a bag is, the same each time, for what differs from bag
/// to bag.
pub(super) fn spot_hash(at: Spot) -> u32 {
    let mixed = (at.x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (at.y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    (mixed >> 32) as u32
}

pub(super) fn spawn_bag(
    commands: &mut Commands,
    assets: &BagAssets,
    (at, origin): (Spot, DrawOrigin),
    (load, size): (Load, Size),
) -> Entity {
    let hash = spot_hash(at);
    let cask = matches!(
        load,
        Load::Cask(_) | Load::Logs { .. } | Load::Ammo { .. } | Load::Shield(_) | Load::Coins
    );
    let variety = match cask {
        true => 0,
        false => (hash % super::bag::VARIETIES as u32) as u8,
    };
    let (lit, remembered) = match cask {
        true if matches!(load, Load::Logs { .. }) => (&assets.log_lit, &assets.cask_remembered),
        true if load == Load::Coins => (&assets.coin_lit, &assets.cask_remembered),
        true => (&assets.cask_lit, &assets.cask_remembered),
        false => (&assets.lit, &assets.remembered),
    };
    let meshes = &assets.bags[&(super::shield::mesh_key(load), variety)];
    // A shield faces its way; the rest are turned by where they are.
    let turned = super::shield::turn_of(load).unwrap_or_else(|| {
        Quat::from_rotation_y((hash >> 8) as f32 % 8.0 * std::f32::consts::FRAC_PI_4)
    });
    let of_bag = OfBag(at);
    let (x, y) = in_cells(at, origin);
    let place = Transform::from_xyz(x * CELL_SIZE, 0.0, y * CELL_SIZE);
    let body = Transform::from_rotation(turned);
    let phase = (hash >> 16) as f32 % 100.0;
    let shade = GroundShade::Round {
        radius: size.radius,
    };
    let root = commands.spawn((place, Visibility::Inherited, shade)).id();
    let hidden = Visibility::Hidden;
    let parts = [
        commands
            .spawn((
                BagPart::Lit,
                of_bag,
                Mesh3d(meshes.lit.clone()),
                MeshMaterial3d(lit.clone()),
                body,
                hidden,
            ))
            .id(),
        commands
            .spawn((
                BagPart::Remembered,
                of_bag,
                Mesh3d(meshes.remembered.clone()),
                MeshMaterial3d(remembered.inside.clone()),
                body,
                hidden,
            ))
            .id(),
        commands
            .spawn((
                Mesh3d(meshes.outline.clone()),
                MeshMaterial3d(assets.outline.clone()),
                body,
            ))
            .id(),
        commands
            .spawn((assets.caster.casting(&meshes.lit), body))
            .id(),
        // Seen through whatever hides it, whether in sight or remembered.
        commands
            .spawn((
                Mesh3d(meshes.lit.clone()),
                MeshMaterial3d(assets.xray_fill.clone()),
                body,
            ))
            .id(),
        commands
            .spawn((
                Mesh3d(meshes.outline.clone()),
                MeshMaterial3d(assets.xray_outline.clone()),
                body,
            ))
            .id(),
        commands
            .spawn((
                BagPart::HoverOutline,
                of_bag,
                Mesh3d(meshes.hover_outline.clone()),
                MeshMaterial3d(assets.outline.clone()),
                body,
                hidden,
            ))
            .id(),
    ];
    let sparkle = commands
        .spawn((
            Sparkle {
                at,
                up: sparkle_up(size),
                behind: size.radius,
                scale: sparkle_scale(size),
                phase,
            },
            of_bag,
            Transform::default(),
            hidden,
        ))
        .id();
    // The main star, and glints off to each side of it.
    for (scale, offset, star_phase) in [
        (1.0, Vec3::ZERO, 0.0),
        (GLINT_SCALE, Vec3::new(5.5, 4.5, 0.2), 1.9),
        (GLINT_SCALE * 0.8, Vec3::new(-6.0, 2.5, 0.2), 3.7),
    ] {
        let star = commands
            .spawn((
                Star {
                    scale,
                    phase: star_phase,
                },
                Mesh3d(assets.star.clone()),
                MeshMaterial3d(assets.sparkle.clone()),
                Transform::from_translation(offset).with_scale(Vec3::splat(scale)),
                ChildOf(sparkle),
            ))
            .id();
        // Just behind it.
        commands.spawn((
            Mesh3d(meshes.star_outline.clone()),
            MeshMaterial3d(assets.star_edge.clone()),
            Transform::from_xyz(0.0, 0.0, -0.5),
            ChildOf(star),
        ));
        commands.spawn((
            BagPart::SparkleHoverOutline,
            of_bag,
            Mesh3d(meshes.star_hover_outline.clone()),
            MeshMaterial3d(assets.star_edge.clone()),
            Transform::from_xyz(0.0, 0.0, -0.6),
            hidden,
            ChildOf(star),
        ));
    }
    commands
        .entity(root)
        .add_children(&parts)
        .add_child(sparkle);
    root
}

/// Puts a bag in the list, or changes how it looks.
pub(super) fn set_bag(
    bags: &mut Bags,
    commands: &mut Commands,
    assets: &BagAssets,
    (at, origin): (Spot, DrawOrigin),
    load: Load,
) {
    if let Some(old) = bags.0.get(&at) {
        if old.load == load {
            return;
        }
        commands.entity(old.root).despawn();
    }
    let size = size_of(load);
    let root = spawn_bag(commands, assets, (at, origin), (load, size));
    bags.0.insert(at, Bag { load, size, root });
}
