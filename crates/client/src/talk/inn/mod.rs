//! Talking to The Way Inn's folk (Garrick Tailor the innkeeper, his cook,
//! barkeeps, waiters and cleaners): a click or tap on one walks up to them
//! and opens a panel like a door's, keyed by the mob. Garrick's has his
//! tutorial quest (`shared::tutorial`): on offer, under way, ready, handed
//! in; the cook and barkeep say what the quest under way needs of them, the
//! barkeep with a Trade button. Words from `tutorial.ftl`.

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::dom::DomInput;
use crate::player::PlayerSystems;
use crate::view3d::View3dSystems;

mod close;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod fab;
mod input;
mod news;
mod open;
mod rooms_page;
mod show;
mod state;

pub(super) fn add(app: &mut App) {
    app.init_resource::<state::InnTalks>()
        .init_resource::<state::RoomsHad>()
        .init_resource::<state::Asking>()
        .add_message::<open::FolkClicked>()
        .add_systems(
            PreUpdate,
            close::close_inn_on_escape
                .after(PointerSystems)
                .before(DomInput::Front)
                .before(super::close_on_escape),
        )
        .add_systems(
            Update,
            (
                (open::ask_when_near, open::follow_click, fab::take_chosen)
                    .chain()
                    .in_set(PlayerSystems::Input)
                    .after(View3dSystems::Click),
                open::on_approached.after(PlayerSystems::Travel),
                fab::offer_talk.in_set(crate::common::FabSystems::Answer),
                (
                    news::read_inn_news,
                    input::read_inn_events,
                    show::show_inn_pages,
                )
                    .chain()
                    .after(close::close_inn_when_left),
                close::close_inn_when_left.after(PlayerSystems::Travel),
            ),
        );
    #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
    debug_api::add(app);
}
