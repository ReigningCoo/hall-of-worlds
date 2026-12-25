//! Abilities: the Character panel's Abilities page, every ability the character
//! knows, its Spells page (the spellbook), and the action bar either side of
//! the Health and Mana circle. See
//! `docs/context/client/abilities.md`.

use bevy::prelude::*;

use crate::common::PointerSystems;
use crate::connection::{ConnectionGone, ForgetOn, OtherCharacter};
use crate::dom::DomInput;
use crate::dom::{DrawObjects, HoldObjects};
use crate::player::PlayerSystems;

mod approach;
mod bar;
mod broken;
mod cancel;
mod cast_bar;
mod cast_design;
mod defend;
mod drag;
mod fab;
mod ferment;
mod held;
mod icons;
mod item_look;
mod manual;
mod mark;
mod marks;
mod own_bar;
mod page;
mod peace;
mod press_juice;
mod press_oil;
mod rain_here;
mod relight;
mod shoot;
mod shot_bars;
mod sneak;
mod spellbook;
mod spells;
mod spots;
mod use_ability;
mod use_slots;
mod vitals_now;
mod wait;
mod wind_up_bar;
mod woodcutting;

pub struct AbilitiesPlugin;

impl Plugin for AbilitiesPlugin {
    fn build(&self, app: &mut App) {
        cancel::add(app);
        // Kept here from the server (`sneak.rs`); `common` has no room left.
        app.init_resource::<own_bar::OwnBar>()
            .init_resource::<fab::GoingTo>()
            .init_resource::<crate::common::Searching>()
            .init_resource::<crate::common::DetectingTraps>()
            .init_resource::<peace::Peace>()
            .init_resource::<drag::Drag>()
            .init_resource::<drag::Aim>()
            .init_resource::<manual::Manual>()
            .init_resource::<press_oil::PressChooser>()
            .init_resource::<press_juice::JuiceChooser>()
            .init_resource::<ferment::Fermenting>()
            .init_resource::<spellbook::SpellbookTab>()
            .init_resource::<cast_bar::CastBar>()
            .add_observer(cast_bar::stop_with_connection)
            // Asked of a server that has gone: closed.
            .forget_on::<ConnectionGone, press_oil::PressChooser>()
            .forget_on::<ConnectionGone, press_juice::JuiceChooser>()
            .forget_on::<ConnectionGone, ferment::Fermenting>()
            // Chosen by the last character.
            .forget_on::<OtherCharacter, manual::Manual>()
            .forget_on::<OtherCharacter, fab::GoingTo>()
            .add_message::<use_ability::UseSlot>()
            .add_message::<use_ability::UseListed>()
            .add_systems(
                Startup,
                (
                    bar::spawn_bar,
                    press_oil::spawn_requester,
                    press_juice::spawn_requester,
                    ferment::spawn_panel,
                ),
            )
            // Before widgets take presses on panels, and the map clicks.
            .add_systems(
                PreUpdate,
                // Either side of `dom` moving what is dragged.
                (
                    drag::drag_abilities
                        .after(PointerSystems)
                        .before(DomInput::Presses)
                        .before(HoldObjects),
                    drag::drop_abilities.after(HoldObjects),
                ),
            )
            .add_systems(
                Update,
                (
                    fab::offer_fighting,
                    fab::offer_tame,
                    fab::offer_cast,
                    fab::offer_level,
                    fab::offer_here,
                    fab::offer_extinguish,
                    fab::offer_relight,
                    fab::offer_identify,
                )
                    .in_set(crate::common::FabSystems::Answer),
            )
            // Once the page and the slots have drawn themselves.
            .add_systems(PostUpdate, mark::mark_abilities.after(DrawObjects))
            .add_systems(
                Update,
                (
                    (page::fill_pages, page::name_abilities),
                    (spellbook::spawn_spellbook, spellbook::name_spells),
                    (
                        spellbook::answer_spellbook,
                        spellbook::show_spellbook,
                        spellbook::grey_scribe,
                    )
                        .chain(),
                    own_bar::take_bar,
                    peace::keep_peace,
                    held::use_by_key,
                    (use_ability::take_timing, relight::show_relighting).chain(),
                    sneak::take_sneaking,
                    // Moving first, then what was chosen by hand, then
                    // automatic abilities if nothing else is waiting.
                    cancel::cancel_by_moving,
                    approach::take_approached,
                    (
                        use_slots::use_slots,
                        fab::take_chosen,
                        fab::change_of_mind,
                        fab::level_chosen,
                        fab::extinguish_chosen,
                        fab::relight_chosen,
                        fab::here_chosen,
                        fab::identify_chosen,
                        fab::ask_at_item,
                        fab::act_on_arrival,
                    )
                        .chain(),
                    (cast_design::take_cast_designs, shoot::take_aimed),
                    manual::ask_wanted,
                    use_ability::use_automatic,
                    (marks::tell_own_panels, shoot::show_aiming),
                    (bar::place_bar, bar::show_bar),
                    (
                        wait::show_wait,
                        (cast_bar::note_cast_asked, cast_bar::show_cast_bar),
                        wind_up_bar::show_wind_up_bar,
                        shot_bars::show_shot_bars,
                    ),
                    (press_oil::answer_requester, press_oil::show_requester),
                    (press_juice::answer_requester, press_juice::show_requester),
                    (ferment::answer_panel, ferment::show_panel),
                )
                    .chain()
                    // Knowing whether the player is moving this frame.
                    .after(PlayerSystems::Travel),
            );
    }
}

#[cfg(test)]
mod tests;
