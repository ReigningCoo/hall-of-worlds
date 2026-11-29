//! Fading a finished bar out: everything drawn in its document (the track,
//! what fills it, its words) made more see-through as it goes. Markup has no
//! opacity, and nor has Bevy's interface, so it is done here, after the
//! documents are built and changed.

use bevy::prelude::*;

use super::bars::Bars;
use super::show::FADE;

/// A node's own colours, kept while its bar fades.
#[derive(Component)]
pub(super) struct Unfaded {
    background: Option<Color>,
    text: Option<Color>,
}

/// How much of a bar shows, from when it began to fade.
pub(super) fn alpha(going: Option<f64>, now: f64) -> f32 {
    going.map_or(1.0, |since| {
        (1.0 - (now - since) / FADE).clamp(0.0, 1.0) as f32
    })
}

fn faded(colour: Color, alpha: f32) -> Color {
    colour.with_alpha(colour.alpha() * alpha)
}

#[allow(clippy::type_complexity)]
pub(super) fn fade_bars(
    time: Res<Time>,
    bars: Res<Bars>,
    children: Query<&Children>,
    mut nodes: Query<(
        Option<&mut BackgroundColor>,
        Option<&mut TextColor>,
        Option<&Unfaded>,
    )>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    for bar in &bars.open {
        let alpha = alpha(bar.going, now);
        for node in children.iter_descendants(bar.document) {
            let Ok((background, text, unfaded)) = nodes.get_mut(node) else {
                continue;
            };
            let Some(unfaded) = unfaded else {
                // Kept the first time it would fade (it is then still as built).
                if alpha < 1.0 {
                    commands.entity(node).insert(Unfaded {
                        background: background.map(|colour| colour.0),
                        text: text.map(|colour| colour.0),
                    });
                }
                continue;
            };
            if let (Some(mut background), Some(own)) = (background, unfaded.background) {
                background.0 = faded(own, alpha);
            }
            if let (Some(mut text), Some(own)) = (text, unfaded.text) {
                text.0 = faded(own, alpha);
            }
        }
    }
}
