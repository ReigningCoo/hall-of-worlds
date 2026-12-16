//! Companions' names over their tokens (companions plan PR 3): "Brindle" in
//! small light words with a shadow, over the model's head (or over it lying),
//! while the token is seen.

use bevy::prelude::*;

use crate::common::{Companioned, Lying};
use crate::view3d::{MODEL_SCALE, ModelAnchor, TokenView, ViewCamera};
use crate::widgets::TextSize;

/// A model's height when it has none yet, in its millimetres.
const NO_MODEL_HEIGHT: f32 = 1700.0;
/// How far over its height the name sits, as a share of it.
const OVER_HEAD: f32 = 0.15;
const NAME: Color = Color::srgb(0.95, 0.92, 0.85);

/// A name over a companion's token: the token's owner (the `Other`).
#[derive(Component)]
pub(super) struct NameOver(Entity);

/// Places a name over every companion's token in sight, spawning those new
/// and taking away those whose token has gone.
#[allow(clippy::type_complexity)]
pub(super) fn show_names(
    ui_scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    tokens: Query<(&TokenView, &GlobalTransform, &InheritedVisibility)>,
    owners: Query<(&Companioned, Option<&Lying>)>,
    models: Query<&ModelAnchor>,
    mut names: Query<(Entity, &NameOver, &mut Node, &mut Visibility)>,
    mut commands: Commands,
) {
    let (camera, eye) = *camera;
    let scale = ui_scale.0.max(0.01);
    let mut placed = Vec::new();
    for (view, token, seen) in &tokens {
        let Ok((companion, lying)) = owners.get(view.owner) else {
            continue;
        };
        let height = match lying {
            Some(lying) => lying.thick,
            None => (models.get(view.model_anchor()).ok())
                .and_then(|anchor| anchor.model())
                .map_or(NO_MODEL_HEIGHT, |model| model.0.height),
        };
        let over = token.translation() + Vec3::Y * height * MODEL_SCALE * (1.0 + OVER_HEAD);
        let at = (camera.world_to_viewport(eye, over).ok()).filter(|_| seen.get());
        placed.push((view.owner, at.map(|at| at / scale), companion.name.clone()));
    }
    for (entity, name, mut node, mut shown) in &mut names {
        let Some(index) = placed.iter().position(|(owner, ..)| *owner == name.0) else {
            commands.entity(entity).despawn();
            continue;
        };
        let (_, at, _) = placed.swap_remove(index);
        place(&mut node, &mut shown, at);
    }
    for (owner, at, words) in placed {
        let (mut node, mut shown) = (point(), Visibility::Hidden);
        place(&mut node, &mut shown, at);
        let shadow = TextShadow {
            offset: Vec2::splat(1.0),
            color: Color::BLACK,
        };
        let text = (Text::new(words), TextSize::Small.font(), TextColor(NAME));
        let layout = TextLayout::new(Justify::Center, LineBreak::NoWrap);
        let over = (NameOver(owner), node, shown, GlobalZIndex(5));
        commands.spawn(over).with_child((text, shadow, layout));
    }
}

/// A point the words are centred on, just above it.
fn point() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(0.0),
        height: px(0.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::FlexEnd,
        ..default()
    }
}

/// Puts a name at `at` (interface pixels), hidden when off screen.
fn place(node: &mut Node, shown: &mut Visibility, at: Option<Vec2>) {
    match at {
        Some(at) => {
            node.left = px(at.x);
            node.top = px(at.y);
            *shown = Visibility::Inherited;
        }
        None => *shown = Visibility::Hidden,
    }
}
