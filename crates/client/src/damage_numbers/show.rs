//! Numbers rise, drift and fade over their tokens, and go once done.

use bevy::prelude::*;

use super::look::{LIFE, fade, offset, scale};
use super::spawn::{Number, NumberText};
use crate::common::Preferences;
use crate::view3d::ViewCamera;

/// Places every number over its token as it is now, and takes away those
/// done, whose token has gone, or all of them once numbers are turned off.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn show_numbers(
    time: Res<Time>,
    preferences: Res<Preferences>,
    ui_scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform), With<ViewCamera>>,
    tokens: Query<(&GlobalTransform, &InheritedVisibility)>,
    mut numbers: Query<(
        Entity,
        &Number,
        &mut Node,
        &mut Visibility,
        &mut UiTransform,
        &Children,
    )>,
    mut texts: Query<(&mut TextColor, &mut TextShadow), With<NumberText>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs_f64();
    let (camera, eye) = *camera;
    let scale_of_ui = ui_scale.0.max(0.01);
    for (entity, number, mut node, mut shown, mut transform, children) in &mut numbers {
        let age = (now - number.born) as f32;
        let token = tokens.get(number.token).ok();
        if age >= LIFE || token.is_none() || !preferences.combat.damage_numbers {
            commands.entity(entity).despawn();
            continue;
        }
        let Some((token, seen)) = token else { continue };
        let over = token.translation() + Vec3::Y * number.above;
        let Some(at) = camera
            .world_to_viewport(eye, over)
            .ok()
            .filter(|_| seen.get())
        else {
            *shown = Visibility::Hidden;
            continue;
        };
        *shown = Visibility::Inherited;
        let at = at / scale_of_ui + offset(age, number.place);
        node.left = px(at.x);
        node.top = px(at.y);
        transform.scale = Vec2::splat(scale(age, number.critical));
        let alpha = number.colour.alpha() * fade(age);
        for child in children {
            if let Ok((mut colour, mut shadow)) = texts.get_mut(*child) {
                colour.0 = number.colour.with_alpha(alpha);
                shadow.color = Color::BLACK.with_alpha(alpha);
            }
        }
    }
}
