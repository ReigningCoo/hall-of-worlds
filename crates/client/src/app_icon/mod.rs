//! The game's icon on its window (desktop): a gate with a planet inside, made by
//! `cargo xtask app-icon`. The program file gets the same icon from
//! `build.rs`, the web page from `index.html`'s favicons, and the Android app
//! from its launcher icons (`mobile/android/`).

#[cfg(desktop)]
mod set;

use bevy::prelude::*;

pub struct AppIconPlugin;

impl Plugin for AppIconPlugin {
    #[cfg_attr(not(desktop), allow(unused_variables))]
    fn build(&self, app: &mut App) {
        #[cfg(desktop)]
        app.add_systems(PostUpdate, set::set_window_icon);
    }
}
