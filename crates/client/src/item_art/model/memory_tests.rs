//! Models take no more memory than they need: dropped once nothing shows them, their
//! meshes only on the graphics card, a smooth body's corners shared.

use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use shared::creature::CreatureKind;
use shared::sheet::Appearance;

use super::*;
use crate::item_art::character_look;

fn look(kind: CreatureKind) -> Look {
    character_look(kind, Default::default(), &Appearance::default(), &[]).expect("a body")
}

fn build(models: &mut CreatureModels, kind: CreatureKind, meshes: &mut Assets<Mesh>) -> TokenModel {
    let (mut materials, mut binds) = (Assets::default(), Assets::default());
    (models.model(&look(kind), meshes, &mut materials, &mut binds)).expect("built")
}

#[test]
fn a_model_nothing_shows_is_dropped_after_a_while() {
    let mut models = CreatureModels::default();
    let mut meshes = Assets::default();
    let shown = build(&mut models, CreatureKind::Human, &mut meshes);
    drop(build(&mut models, CreatureKind::Wolf, &mut meshes));
    let at = Duration::from_secs;
    models.drop_unused(at(100));
    models.drop_unused(at(159));
    assert_eq!(models.len(), 2, "kept a while");
    models.drop_unused(at(160));
    assert_eq!(models.len(), 1, "only the one shown");
    let again = build(&mut models, CreatureKind::Human, &mut meshes);
    assert_eq!(shown, again);
}

#[test]
fn a_model_shown_again_in_time_is_kept() {
    let mut models = CreatureModels::default();
    let mut meshes = Assets::default();
    let at = Duration::from_secs;
    drop(build(&mut models, CreatureKind::Human, &mut meshes));
    models.drop_unused(at(0));
    let shown = build(&mut models, CreatureKind::Human, &mut meshes);
    models.drop_unused(at(59));
    drop(shown);
    // Its time starts again.
    models.drop_unused(at(70));
    models.drop_unused(at(129));
    assert_eq!(models.len(), 1);
    models.drop_unused(at(130));
    assert_eq!(models.len(), 0);
}

#[test]
fn its_meshes_are_kept_only_on_the_graphics_card() {
    let mut meshes = Assets::default();
    let model = build(
        &mut CreatureModels::default(),
        CreatureKind::Human,
        &mut meshes,
    );
    let all = (model.0.parts.iter().map(|(mesh, _)| mesh)).chain([&model.0.hull, &model.0.skin]);
    for mesh in all {
        let usage = meshes.get(mesh).expect("built").asset_usage;
        assert_eq!(usage, RenderAssetUsages::RENDER_WORLD);
    }
}

#[test]
fn a_smooth_bodys_corners_are_shared() {
    let mut meshes = Assets::default();
    let model = build(
        &mut CreatureModels::default(),
        CreatureKind::Wolf,
        &mut meshes,
    );
    let (mut corners, mut kept) = (0, 0);
    for (mesh, _) in &model.0.parts {
        let mesh = meshes.get(mesh).expect("built");
        kept += mesh.count_vertices();
        corners += (mesh.indices()).map_or(mesh.count_vertices(), |indices| indices.len());
    }
    assert!(kept * 2 < corners, "{kept} kept of {corners}");
}
