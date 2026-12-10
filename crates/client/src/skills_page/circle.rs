//! Each row's circle, drawn in its `icon` canvas once the row is built: the
//! skill's icon in white with a black outline (as abilities' are), on a round
//! coloured by the attributes it leans on, with a ring round its edge for its
//! own value (specialising's second ring isn't built yet).

use bevy::prelude::*;
use shared::skill::{SkillId, Skills, VALUE_SCALE};

use super::icons::icon_path;
use super::markup::FORM;
use crate::widgets::{
    INK, Shade, SkillRing, UiId, attribute_colour, skill_ring, spawn_outlined_icon,
};

/// The circle's size, the canvas's.
const SIZE: f32 = 32.0;
/// How much of the circle its icon fills, as a share of its width.
const ICON_SHARE: f32 = 0.68;

/// On a row's `icon` canvas: the skill it shows, for its popup.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct SkillIcon(pub SkillId);

/// A skill's ring, kept up to date by `values::show_values`.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct RingOf(pub SkillId);

/// Draws the circle in each new row's canvas.
pub(super) fn draw_circles(
    new: Query<(Entity, &UiId), Added<UiId>>,
    sheet: Res<crate::character::CharacterSheet>,
    assets: Res<AssetServer>,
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
        let icon = icon_path(skill).map(|path| assets.load(path));
        let value = ring_value(&sheet.0.skills, skill);
        let mut canvas = commands.entity(canvas);
        canvas.insert(SkillIcon(skill));
        canvas.with_children(|canvas| spawn_circle(canvas, skill, value, icon));
    }
}

fn spawn_circle(
    canvas: &mut ChildSpawnerCommands,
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
    round.with_child((skill_ring(SkillRing::of(value, false)), RingOf(skill)));
}

/// A skill's own value as its ring shows it.
pub(super) fn ring_value(skills: &Skills, id: SkillId) -> f32 {
    skills.value(id) as f32 / VALUE_SCALE as f32
}

/// A value in hundredths as words, to a tenth: 2581 is "25.8".
pub(super) fn tenths(hundredths: u32) -> String {
    let tenths = hundredths * 10 / VALUE_SCALE;
    format!("{}.{}", tenths / 10, tenths % 10)
}

#[cfg(test)]
mod tests;
