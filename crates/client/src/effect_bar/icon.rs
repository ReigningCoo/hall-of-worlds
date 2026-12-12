//! One effect's icon, of any size, wherever a list of effects is drawn (the
//! bar at the top for the player's own, `group`'s members down the left for
//! theirs): its frame in the effect's colour, the icon, and a shade growing
//! down from the top as it runs out. Each icon keeps its effect, so its shade
//! and its popup (`popup.rs`) need no list of their own.

use bevy::prelude::*;
use shared::bonus::Effect;

use super::looks::{colour, gone, icon_path};
use crate::common::ServerTick;
use crate::dom::Solid;
use crate::widgets::{ITEM_EDGE, spawn_outlined_icon};

/// How dark the shade is, as the action bar's.
const SHADE: Color = Color::srgba(0.0, 0.0, 0.0, 0.6);

/// On each icon's frame: the effect it shows, as it was when drawn.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct EffectIcon(pub Effect);

/// On each icon's shade: the effect's start and end, and the frame's size.
#[derive(Component)]
pub(super) struct EffectShade {
    effect: Effect,
    size: f32,
}

/// The frame's edge and the space inside it round the icon, for a frame
/// `size` across: 2 and 4 at an action bar slot's size, never under 1.
fn edge_and_inset(size: f32) -> (f32, f32) {
    (
        (size / 24.0).round().max(1.0),
        (size / 12.0).round().max(1.0),
    )
}

/// An effect's icon `size` pixels square, with its shade, in `row`.
pub fn spawn_effect_icon(
    row: &mut ChildSpawnerCommands,
    effect: &Effect,
    size: f32,
    assets: &AssetServer,
) {
    let (edge, inset) = edge_and_inset(size);
    let radius = BorderRadius::all(px((size / 12.0).max(2.0)));
    let frame = Node {
        width: px(size),
        height: px(size),
        border: UiRect::all(px(edge)),
        padding: UiRect::all(px(inset)),
        border_radius: radius,
        ..default()
    };
    let colours = (
        BackgroundColor(colour(effect)),
        BorderColor::from(ITEM_EDGE),
    );
    let icon = assets.load(icon_path(effect.source));
    row.spawn((frame, colours, Solid, EffectIcon(effect.clone())))
        .with_children(|frame| {
            spawn_outlined_icon(frame, icon, Color::WHITE);
            // Over the whole frame, growing down from the top.
            let shade = Node {
                position_type: PositionType::Absolute,
                left: px(-edge),
                right: px(-edge),
                top: px(-edge),
                height: percent(0),
                border_radius: radius,
                ..default()
            };
            let effect = effect.clone();
            frame.spawn((shade, BackgroundColor(SHADE), EffectShade { effect, size }));
        });
}

/// Sizes each shade to how much of its effect's time has gone.
pub(super) fn show_shades(
    clock: Res<ServerTick>,
    time: Res<Time>,
    mut shades: Query<(&mut Node, &EffectShade)>,
) {
    let Some(now) = clock.now(time.elapsed_secs_f64()) else {
        return;
    };
    for (mut node, shade) in &mut shades {
        // Over the edge too, which the frame's height doesn't count.
        let height = Val::Px(shade.size * gone(&shade.effect, now));
        if node.height != height {
            node.height = height;
        }
    }
}

#[cfg(test)]
mod tests;
