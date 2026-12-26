//! Drawing the pictures asked for, a page at a time.

use bevy::platform::time::Instant;
use bevy::prelude::*;
use std::time::Duration;

use shared::herb::Herbs;

use super::copy::PageCopies;
use super::edge::Reach;
use super::fill::{fill as fill_picture, fills};
use super::parts::parts_of;
use super::{
    Batch, EdgeMaterial, ItemPicture, ItemPictures, PAGES, PaintMaterial, Paints, ShapeMaterial,
    StillCompiling, Tune, VIEW_WIDTH, spawn_batch, spawn_cell,
};
use crate::common::HerbTable;

/// How long building models may take in a frame, so a panel full of new things
/// doesn't stall one. What is built in a frame is drawn as one page.
const BUILD_TIME: Duration = Duration::from_millis(10);

pub(super) fn fill_pictures(
    mut pictures: ResMut<ItemPictures>,
    mut images: ResMut<Assets<Image>>,
    mut new: Query<(&ItemPicture, &mut ImageNode), Added<ItemPicture>>,
) {
    for (picture, mut node) in &mut new {
        node.image = pictures.picture(picture.look.clone(), picture.pixels, &mut images);
    }
}

type Stores<'w> = (
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
    ResMut<'w, Assets<EdgeMaterial>>,
    ResMut<'w, Assets<Image>>,
    ResMut<'w, Assets<PaintMaterial>>,
    ResMut<'w, Assets<ShapeMaterial>>,
    Res<'w, Tune>,
);

/// Finishes pages once drawn and copied, and starts one with as many waiting
/// pictures as can be built this frame, while there is a page free.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_pictures(
    mut commands: Commands,
    mut pictures: ResMut<ItemPictures>,
    mut stores: Stores,
    mut batches: Query<(Entity, &mut Batch)>,
    compiling: Res<StillCompiling>,
    mut copies: ResMut<PageCopies>,
    herbs: Res<HerbTable>,
) {
    let started = Instant::now();
    copies.0.clear();
    let mut busy = [false; PAGES];
    for (entity, mut batch) in &mut batches {
        busy[batch.slot] = true;
        if compiling.0 > 0 {
            continue;
        }
        batch.frames_left -= 1;
        if batch.frames_left == 0 {
            // Copied in the frames before.
            pictures.drawn += batch.cells.len() as u64;
            commands.entity(entity).despawn();
            continue;
        }
        let page = batch.page.id();
        copies.0.extend(
            batch
                .cells
                .iter()
                .map(|(rect, picture)| (page, *rect, picture.id())),
        );
    }
    let Some(first) = pictures.waiting.front() else {
        return;
    };
    let Some(slot) = (0..PAGES).find(|&slot| !busy[slot]) else {
        return;
    };
    let size = first.look.picture_size(first.pixels);
    let mut batch = Batch::new(slot, size, &mut stores.3, &mut stores.0);
    let entity = commands.spawn_empty().id();
    fill(
        &mut commands,
        (entity, &mut batch),
        &mut pictures,
        &mut stores,
        (started, &herbs.0),
    );
    spawn_batch(&mut commands, entity, batch);
}

/// Takes waiting pictures onto the page while there is room and time this frame.
fn fill(
    commands: &mut Commands,
    (entity, batch): (Entity, &mut Batch),
    pictures: &mut ItemPictures,
    (meshes, materials, edges, _, paints, shapes, tune): &mut Stores,
    (started, herbs): (Instant, &Herbs),
) {
    while let Some(next) = pictures.waiting.front() {
        if started.elapsed() > BUILD_TIME && !batch.cells.is_empty() {
            return;
        }
        let Some(rect) = batch.shelves.place(next.look.picture_size(next.pixels)) else {
            return;
        };
        let Some(next) = pictures.waiting.pop_front() else {
            return;
        };
        let building = Instant::now();
        let (cells, filling) = (next.look.cells(), fills(&next.look) && tune.d.x > 0.5);
        let mut parts = parts_of(next.look, herbs, meshes, materials);
        if filling {
            fill_picture(&mut parts, cells, next.asked, meshes);
        }
        pictures.building += building.elapsed();
        // As thick on the screen whatever the detail.
        let detail = next.pixels as f32 / next.asked as f32;
        let reach = Reach {
            edge: (tune.d.y * detail).round() as u32,
            line: (tune.c.y * detail).round() as u32,
            unit: (next.pixels as f32 / VIEW_WIDTH) as u32,
        };
        let edge = MeshMaterial3d(batch.edge(reach, edges, tune));
        let paints = Paints {
            made_of: materials,
            paints,
            shapes,
            tune,
        };
        spawn_cell(commands, (entity, batch), rect, parts, edge, paints);
        batch.cells.push((rect, next.picture));
    }
}
