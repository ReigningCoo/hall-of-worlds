//! Each row's circle, drawn in its `icon` canvas once the row is built (the
//! Skills tab's, and Learn Skills' through `SkillCircle`): the
//! skill's icon in white with a black outline (as abilities' are), on a round
//! coloured by the attributes it leans on, with a ring round its edge for its
//! own value (specialising's second ring isn't built yet).

use bevy::prelude::*;
use shared::skill::{SkillId, VALUE_SCALE};

use super::icons::icon_path;
use super::markup::FORM;
use crate::widgets::{
    INK, Shade, SkillRing, UiId, attribute_colour, skill_ring, spawn_outlined_icon,
};

/// The circle's size, the canvas's.
const SIZE: f32 = 32.0;
/// How much of the circle its icon fills, as a share of its width.
const ICON_SHARE: f32 = 0.68;

/// On a row's `icon` canvas in the Skills tab: the skill it shows, for its
/// popup.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct SkillIcon(pub SkillId);

/// A skill's circle, drawn in the canvas it is put on (the Skills tab's and
/// Learn Skills' `icon`s): its ring follows `value` (hundredths, as
/// `Skills::value`), which whoever put it there keeps up to date.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkillCircle {
    pub skill: SkillId,
    pub value: u32,
}

/// On a circle's ring: the canvas whose `SkillCircle` it follows.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct RingOf(Entity);

/// Gives each new canvas of the Skills tab its circle, at the character's
/// value.
pub(super) fn tag_icons(
    new: Query<(Entity, &UiId), Added<UiId>>,
    sheet: Res<crate::character::CharacterSheet>,
    mut commands: Commands,
) {
    for (canvas, id) in &new {
        let (FORM, "icon") = id.parts() else {
            continue;
        };
        let number = id.index().and_then(|at| u16::try_from(at).ok());
        let Some(skill) = number.and_then(SkillId::from_number) else {
            continue;
        };
        let value = sheet.0.skills.value(skill);
        commands
            .entity(canvas)
            .insert((SkillIcon(skill), SkillCircle { skill, value }));
    }
}

/// Draws the circle in each canvas given one.
pub(super) fn draw_circles(
    new: Query<(Entity, &SkillCircle), Added<SkillCircle>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    for (canvas, circle) in &new {
        let icon = icon_path(circle.skill).map(|path| assets.load(path));
        let value = ring_value(circle.value);
        commands.entity(canvas).with_children(|holder| {
            spawn_circle(holder, canvas, circle.skill, value, icon);
        });
    }
}

/// Each ring as its circle's value now.
pub(super) fn follow_circles(
    changed: Query<(), Changed<SkillCircle>>,
    circles: Query<&SkillCircle>,
    mut rings: Query<(&RingOf, &mut SkillRing)>,
) {
    if changed.is_empty() {
        return;
    }
    for (of, mut ring) in &mut rings {
        if let Ok(circle) = circles.get(of.0) {
            ring.set_if_neq(SkillRing::of(ring_value(circle.value), false));
        }
    }
}

fn spawn_circle(
    canvas: &mut ChildSpawnerCommands,
    of: Entity,
    skill: SkillId,
    value: f32,
    icon: Option<Handle<Image>>,
) {
    let round = (
        Node {
            width: px(SIZE),
            height: px(SIZE),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(attribute_colour(skill.leans(), Shade::Skill)),
        BorderColor::all(INK),
    );
    let mut round = canvas.spawn(round);
    if let Some(icon) = icon {
        let inset = percent((1.0 - ICON_SHARE) / 2.0 * 100.0);
        let holder = Node {
            position_type: PositionType::Absolute,
            left: inset,
            top: inset,
            width: percent(ICON_SHARE * 100.0),
            height: percent(ICON_SHARE * 100.0),
            ..default()
        };
        round.with_children(|round| {
            round
                .spawn(holder)
                .with_children(|holder| spawn_outlined_icon(holder, icon, Color::WHITE));
        });
    }
    round.with_child((skill_ring(SkillRing::of(value, false)), RingOf(of)));
}

/// A value in hundredths as its ring shows it.
fn ring_value(hundredths: u32) -> f32 {
    hundredths as f32 / VALUE_SCALE as f32
}

/// A value in hundredths as words, to a tenth: 2581 is "25.8".
pub(super) fn tenths(hundredths: u32) -> String {
    let tenths = hundredths * 10 / VALUE_SCALE;
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
