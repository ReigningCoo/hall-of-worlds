//! Names over heads, in small light words with a shadow: companions' always
//! ("Brindle", companions plan PR 3), and that of whoever is pointed at or
//! targeted (owner, 2026-12-23), as the pointer names them; over the model's
//! head (or over it lying), while the token is seen. Nobody else gets one.

use bevy::prelude::*;

use crate::common::{Companioned, Flies, HoverName, Lying, Other, Target};
use crate::view3d::{HoveredToken, MODEL_SCALE, ModelAnchor, TokenView, ViewCamera};
use crate::widgets::TextSize;

/// A model's height when it has none yet, in its millimetres.
const NO_MODEL_HEIGHT: f32 = 1700.0;
/// How far over its height the name sits, as a share of it.
const OVER_HEAD: f32 = 0.15;
const NAME: Color = Color::srgb(0.95, 0.92, 0.85);

/// A name over someone's token: the token's owner (the `Other`).
#[derive(Component)]
pub(super) struct NameOver(Entity);

/// Who a name may be of.
type Named = (
    &'static Other,
    Option<&'static Companioned>,
    Option<&'static HoverName>,
    Option<&'static Lying>,
    Has<Flies>,
);

/// What is written over someone's head, if anything.
fn words(
    companion: Option<&Companioned>,
    name: Option<&HoverName>,
    chosen: bool,
) -> Option<String> {
    match companion {
        Some(companion) => Some(companion.name.clone()),
        None => name.filter(|_| chosen).map(|name| name.0.clone()),
    }
}

/// Places every name to be shown over its token, spawning those new and
/// taking away the rest.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_names(
    ui_scale: Res<UiScale>,
    (target, hovered): (Res<Target>, Res<HoveredToken>),
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    tokens: Query<(&TokenView, &GlobalTransform, &InheritedVisibility)>,
    owners: Query<Named>,
    models: Query<&ModelAnchor>,
    joints: Query<&Transform>,
    mut names: Query<(Entity, &NameOver, &mut Node, &mut Visibility)>,
    mut commands: Commands,
) {
    let (camera, eye) = *camera;
    let scale = ui_scale.0.max(0.01);
    let mut placed = Vec::new();
    for (view, token, seen) in &tokens {
        let Ok((other, companion, name, lying, flies)) = owners.get(view.owner) else {
            continue;
        };
        let chosen = target.0 == Some(other.id) || hovered.0 == Some(view.owner);
        let Some(words) = words(companion, name, chosen) else {
            continue;
        };
        let anchor = models.get(view.model_anchor()).ok();
        let height = match lying {
            Some(lying) => lying.thick,
            None => (anchor.and_then(ModelAnchor::model))
                .map_or(NO_MODEL_HEIGHT, |model| model.0.height),
        };
        // A flyer's whole body is up there (`animation` lifts its root joint).
        let aloft = anchor.filter(|_| flies).map_or(0.0, |anchor| {
            let rest = anchor.model().map(|model| model.0.rig.rest_local(0).y);
            let root = anchor.joints().first();
            let now = root.and_then(|&joint| joints.get(joint).ok());
            now.zip(rest)
                .map_or(0.0, |(now, rest)| now.translation.y - rest)
        });
        let over =
            token.translation() + Vec3::Y * (height * (1.0 + OVER_HEAD) + aloft) * MODEL_SCALE;
        let at = (camera.world_to_viewport(eye, over).ok()).filter(|_| seen.get());
        placed.push((view.owner, at.map(|at| at / scale), words));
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

#[cfg(test)]
mod tests;
