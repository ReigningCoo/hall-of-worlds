//! Binding the resized pictures again: a material's bind group is made when
//! the material changes, not when a picture it reads is resized, so after
//! `targets::fit` resizes them every pass's material is marked changed, or
//! the passes that never change (the jump flood's) keep reading the
//! pictures as they were. `Assets::get_mut` marks an asset changed only
//! once its guard is used mutably, so `touch` does that.

use bevy::prelude::*;
use bevy::sprite_render::Material2d;

use super::bounce::BounceMaterial;
use super::cascades::CascadeMaterial;
use super::jump_flood::{JumpMaterial, SeedMaterial};
use super::light::GatherMaterial;
use super::show::ShowMaterial;
use super::targets::Targets;

/// Marks every pass's material changed after the pictures were resized.
pub(super) fn rebind(
    targets: Res<Targets>,
    mut bounces: ResMut<Assets<BounceMaterial>>,
    mut seeds: ResMut<Assets<SeedMaterial>>,
    mut jumps: ResMut<Assets<JumpMaterial>>,
    mut cascades: ResMut<Assets<CascadeMaterial>>,
    mut gathers: ResMut<Assets<GatherMaterial>>,
    mut shows: ResMut<Assets<ShowMaterial>>,
) {
    if !targets.is_changed() {
        return;
    }
    touch(&mut bounces);
    touch(&mut seeds);
    touch(&mut jumps);
    touch(&mut cascades);
    touch(&mut gathers);
    touch(&mut shows);
}

/// Marks each material of one kind changed, so it is bound again.
fn touch<M: Material2d>(materials: &mut Assets<M>) {
    let ids: Vec<_> = materials.ids().collect();
    for id in ids {
        if let Some(mut material) = materials.get_mut(id) {
            // Only a mutable use sends `AssetEvent::Modified`.
            let _: &mut M = &mut material;
        }
    }
}
