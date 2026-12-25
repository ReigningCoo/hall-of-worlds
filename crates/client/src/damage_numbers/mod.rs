//! Floating numbers: harm and healing rising and fading over whoever took
//! it (combat feedback plan PR 1), while Settings' "Show Damage Numbers" is
//! on. See `docs/context/client/damage_numbers.md`.

mod look;
mod place;
mod show;
mod spawn;
mod told;

use bevy::prelude::*;

pub struct DamageNumbersPlugin;

impl Plugin for DamageNumbersPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (spawn::spawn_numbers, show::show_numbers)
                .chain()
                // Placed before the interface's layout, or they show a frame late.
                .after(TransformSystems::Propagate)
                .before(bevy::ui::UiSystems::Layout),
        );
    }
}
