//! Tokens of kinds with a body show a 3D model of it, dressed in whatever is drawn,
//! standing on the token in place of their icon; other kinds keep the icon.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::livestock::Stage;
use shared::sheet::Appearance;
use shared::wear::WornLook;

use crate::character::CharacterSheet;
use crate::common::TokenModel;
use crate::inventory::Carried;
use crate::item_art::{CreatureModels, at_own_size, character_look_at};
use crate::player::Player;

use super::morph::Morphing;

/// What building a dressed model needs.
#[derive(SystemParam)]
pub(super) struct Drawing<'w> {
    pub(super) models: ResMut<'w, CreatureModels>,
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,
    pub(super) materials: ResMut<'w, Assets<crate::common::ModelMaterial>>,
    pub(super) binds: ResMut<'w, Assets<bevy::mesh::skinning::SkinnedMeshInverseBindposes>>,
}

impl Drawing<'_> {
    /// The model of a creature of this kind and gender at this stage of its life,
    /// looking like this, wearing these, if its kind has a body to draw. Built once
    /// for each look.
    pub(super) fn dressed(
        &mut self,
        kind: CreatureKind,
        gender: Gender,
        stage: Stage,
        appearance: &Appearance,
        worn: &[WornLook],
    ) -> Option<TokenModel> {
        self.dressed_at(kind, (gender, stage, None), appearance, worn)
    }

    /// `dressed`, at a size of its own if it has one (a split ooze's or
    /// slime's half: `EntityLook::size`).
    pub(super) fn dressed_at(
        &mut self,
        kind: CreatureKind,
        (gender, stage, size): (Gender, Stage, Option<shared::creature::Size>),
        appearance: &Appearance,
        worn: &[WornLook],
    ) -> Option<TokenModel> {
        let look = character_look_at(kind, gender, stage, appearance, worn)?;
        let look = match size {
            Some(size) => at_own_size(look, kind, size),
            None => look,
        };
        self.model(&look)
    }

    /// The model of a look, built once.
    pub(super) fn model(&mut self, look: &crate::item_art::Look) -> Option<TokenModel> {
        self.models
            .model(look, &mut self.meshes, &mut self.materials, &mut self.binds)
    }
}

/// What the player's own token is drawn from.
type OwnLook = (CreatureKind, Gender, Appearance, Vec<WornLook>);

/// The player's own token shows them as they are dressed, whenever that changes, and
/// changing into their new body when their kind changes.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_own_dress(
    carried: Res<Carried>,
    sheet: Res<CharacterSheet>,
    time: Res<Time>,
    mut drawing: Drawing,
    mut drawn: Local<Option<OwnLook>>,
    player: Single<(Entity, Option<&mut Morphing>), With<Player>>,
    mut commands: Commands,
) {
    if !carried.is_changed() && !sheet.is_changed() && drawn.is_some() {
        return;
    }
    let kind = carried.0.creature;
    let appearance = sheet.0.appearance.clone();
    let worn = carried.0.shown();
    // Their gender too: the next character played may differ only by that.
    let now = (kind, sheet.0.gender, appearance, worn);
    if drawn.as_ref() == Some(&now) {
        return;
    }
    let picture = drawing.dressed(now.0, now.1, Stage::Adult, &now.2, &now.3);
    let (entity, morphing) = player.into_inner();
    let changed = drawn.as_ref().filter(|(kind, ..)| *kind != now.0);
    let started = changed.and_then(|(kind, _, appearance, _)| {
        let now_seconds = time.elapsed_secs_f64();
        drawing.morph(
            (*kind, appearance),
            (now.0, &now.2),
            picture.clone(),
            now_seconds,
        )
    });
    if let Some(morph) = started {
        commands.entity(entity).insert(morph);
    } else if let Some(mut morphing) = morphing {
        // Still changing: it ends on this.
        morphing.then = picture;
    } else {
        show(&mut commands, entity, picture);
    }
    *drawn = Some(now);
}

/// Shows this model on a token, or its tile with none.
pub(super) fn show(commands: &mut Commands, entity: Entity, model: Option<TokenModel>) {
    match model {
        Some(model) => commands.entity(entity).insert(model),
        None => commands.entity(entity).remove::<TokenModel>(),
    };
}
