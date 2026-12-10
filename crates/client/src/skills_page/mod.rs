//! The Skills page, the Character panel's Skills tab (K): the skills the
//! character knows as nested accordions, a row each with its circle, name and
//! value, and a popup on its circle. See `docs/context/client/skills_page.md`.

use bevy::prelude::*;

use crate::dom::{BuildDocuments, ClosePopups};

mod circle;
mod details;
mod icons;
mod markup;
mod popup;
mod remember;
mod rows;
mod show;
mod values;

pub use icons::icon_path as skill_icon;

pub struct SkillsPagePlugin;

impl Plugin for SkillsPagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<show::SkillsTab>()
            .init_resource::<popup::SkillPopup>()
            .add_systems(
                Update,
                (
                    show::spawn_tab,
                    show::show_rows,
                    circle::draw_circles,
                    values::show_values,
                    remember::remember_open,
                )
                    .chain(),
            )
            .add_systems(
                PostUpdate,
                (popup::forget_closed, popup::follow_pointer, popup::keep_up)
                    .chain()
                    .after(ClosePopups)
                    .before(BuildDocuments),
            );
    }
}
