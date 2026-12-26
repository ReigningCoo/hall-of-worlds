//! The system menu: Esc or the gear button top right opens a small panel with
//! Continue, Settings, Credits, Logout and Quit, and while it is open single
//! player is paused. The same menu, with Play, is the startup menu. See
//! `docs/context/client/system_menu.md`.

mod settings;

use bevy::prelude::*;

use crate::dom::DomInput;

// Split into files (`cargo xtask lint` keeps files small).
mod connect;
mod credits;
#[cfg(not(target_arch = "wasm32"))]
mod full_screen_key;
mod icons;
mod input;
mod online;
mod over_loading;
mod panel;
mod refusal;
mod requesters;
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
mod server_options;
mod show;
mod slow_drawing;
mod spawn;
mod state;

use input::{take_input, takes_input};
use show::{ask_for_pause, darken_behind, show_buttons, show_ended_page, show_menu};
use spawn::spawn_menu;
pub use state::SystemMenu;
use state::{Action, GearButton, Layer, MainPanel, MenuButton, PausedText};

// Server Options', which only desktops have (`common::CAN_HOST`).
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
const MARGIN: f32 = 20.0;
// Server Options', which only desktops have (`common::CAN_HOST`).
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
const BUTTON_ROW: f32 = 38.0;
// Server Options', which only desktops have (`common::CAN_HOST`).
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
const GAP: f32 = 8.0;
// Server Options', which only desktops have (`common::CAN_HOST`).
#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
const FONT: crate::widgets::TextSize = crate::widgets::TextSize::Large;

pub struct SystemMenuPlugin;

impl Plugin for SystemMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SystemMenu>()
            .init_resource::<connect::ConnectForm>()
            .init_resource::<refusal::TriedServer>()
            .init_resource::<connect::AddressCheck>()
            .init_resource::<settings::GraphicsForm>()
            .init_resource::<settings::GraphicsShown>()
            .init_resource::<settings::ShownAs>()
            .init_resource::<settings::GraphicsTrial>()
            .add_systems(Startup, spawn_menu)
            .add_systems(
                PreUpdate,
                take_input.in_set(DomInput::Front).run_if(takes_input),
            )
            .add_systems(
                PreUpdate,
                over_loading::open_over_loading
                    .run_if(crate::loading_screen::takes_input)
                    .run_if(over_loading::was_playing)
                    .after(crate::common::PointerSystems)
                    .before(crate::loading_screen::TakesAllInput),
            )
            .add_systems(Update, over_loading::raise_gear)
            .add_systems(
                Update,
                (
                    (
                        requesters::bind_requesters,
                        credits::bind_credits,
                        panel::bind_main_panel,
                        connect::bind_popups,
                        connect::bind_connect,
                        settings::bind_settings,
                    ),
                    (show_menu, darken_behind),
                    show_buttons,
                    credits::start_credits,
                    refusal::show_refusal,
                    slow_drawing::warn_of_slow_drawing,
                    (
                        connect::open_connect,
                        connect::check_address,
                        connect::use_connect,
                        connect::show_connect,
                        connect::show_mark,
                    )
                        .chain(),
                    connect::fill_server_list,
                    ask_for_pause,
                    settings::show_interface_page,
                    settings::use_pages,
                    settings::show_audio_page,
                    settings::use_audio_page,
                    settings::show_graphics_page,
                    (settings::use_graphics_page, settings::run_trial).chain(),
                    settings::use_graphics_options,
                    (
                        settings::keep_shown_role,
                        settings::use_difficulty,
                        settings::show_gameplay_page,
                    )
                        .chain(),
                    settings::use_shown_role,
                    settings::use_gameplay_page,
                    (
                        (settings::use_trading_row, settings::show_trading_row).chain(),
                        (settings::use_chat_rows, settings::show_chat_rows).chain(),
                        (settings::use_combat_rows, settings::show_combat_rows).chain(),
                    ),
                ),
            )
            .init_resource::<settings::TakenKeys>()
            .add_systems(
                Update,
                (
                    online::use_online,
                    online::show_online,
                    online::show_online_failure,
                ),
            )
            .add_systems(
                Update,
                (
                    settings::use_controls_page,
                    settings::show_controls_page,
                    settings::forget_taken,
                )
                    .chain(),
            );
        // Alt+Enter: native only.
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(
            PreUpdate,
            full_screen_key::toggle_full_screen
                .after(bevy::input::InputSystems)
                .before(DomInput::Presses),
        );
        // This game's own server opened to others: desktops only.
        #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
        app.add_systems(
            Update,
            (
                (
                    server_options::run_server_options,
                    server_options::run_upnp_rows,
                )
                    .chain(),
                server_options::run_difficulty_boxes,
                server_options::bind_server_options,
            ),
        );
    }
}

#[cfg(test)]
mod tests;
