//! The Skills page, the Character panel's Skills tab (K): the skills the
//! character knows as nested accordions, a row each with its circle, name and
//! value, and a popup on its circle; the rows, circles and open rows are also
//! Learn Skills'. See `docs/context/client/skills_page.md`.

use bevy::prelude::*;

use crate::dom::{BuildDocuments, ClosePopups};

mod circle;
mod details;
mod icons;
mod markup;
mod popup;
mod remember;
mod row;
mod rows;
mod show;
mod values;

pub use circle::SkillCircle;
pub use icons::icon_path as skill_icon;
pub use remember::{open_skill_rows, remember_skill_row};
pub use row::{fill_skill_row, show_skill_value};
pub use rows::{all_rows, known_rows};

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
                    circle::tag_icons,
                    circle::draw_circles,
                    values::show_values,
                    circle::follow_circles,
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
