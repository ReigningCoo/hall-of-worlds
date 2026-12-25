//! The Magic panel (magic plan PR 9, `docs/context/design/magic.md`, on
//! `craft_panel` since 2026-11-28): opened by the Magic ability on its
//! Design tab, or by P on Grimoire (the spellbook, filled by `abilities`).
//! Design builds a spell from the wheres and the effects along the top
//! (wheres not yet unlocked pale), clicked or dragged down into a row of
//! steps; a step holds wheres (the same one, as often as it was added) or
//! effects in order, never both, with no counts: one used twice is added
//! twice (owner, 2026-11-23); the filters are toggles over the first step.
//! Steps, and the wheres and effects in them, are moved by dragging, and
//! dragged off (or right-clicked) to take them out. What it costs, the
//! picture it will have and what is wrong show as it is built
//! (`shared::spell`, the server's own rules); Save keeps it in the spellbook
//! under the Name box's name or the automatic one, and Replace swaps a spell
//! loaded by Grimoire's Edit (`EditSpell`) for it. See
//! `docs/context/client/spell_design.md`.

mod cast;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod draft;
mod drag;
mod markup;
mod nodes;
mod open;
mod piece;
mod places;
mod preview;
mod refused;
mod right_click;
mod rows;
mod side;
mod spots;
mod steps;
mod toggles;
mod units;
mod words;

use bevy::prelude::*;
use shared::spell::{BookSpell, Spell};

use crate::common::PointerSystems;
use crate::dom::{DomInput, HoldObjects};

/// Opens the panel on its Design tab, or closes it if it is open (the Magic
/// ability used, by `abilities`).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct OpenSpellDesign;

/// Puts a spell from the spellbook on the Design tab to be changed, in
/// place of the design there, opening the panel if closed, with Replace
/// offered (`abilities`, on Grimoire's Edit).
#[derive(Message, Clone, Debug)]
pub struct EditSpell(pub BookSpell);

/// The panel's Cast: cast this design as it is, in the book or not, aimed and
/// queued as a spell slot pressed (`abilities`).
#[derive(Message, Clone, Debug)]
pub struct CastDesign(pub Spell);

/// The design the panel's preview shows, with the player's own name for it
/// if it kept one (none while the panel is closed or empty), for the spell
/// popup on the preview (`spell_popup`).
#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct PreviewSpell(pub Option<(Spell, Option<String>)>);

pub struct SpellDesignPlugin;

impl Plugin for SpellDesignPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<draft::Draft>()
            .add_observer(draft::forget_design)
            .init_resource::<drag::DesignDrag>()
            .init_resource::<drag::DesignAim>()
            .init_resource::<PreviewSpell>()
            .add_message::<OpenSpellDesign>()
            .add_message::<EditSpell>()
            .add_message::<CastDesign>()
            .add_systems(
                PreUpdate,
                (
                    drag::press_design
                        .after(PointerSystems)
                        .after(DomInput::Find)
                        .before(DomInput::Presses)
                        .before(HoldObjects),
                    right_click::remove_on_right_click
                        .after(PointerSystems)
                        .after(DomInput::Find)
                        .before(DomInput::Presses),
                    drag::drop_on_design.after(HoldObjects),
                ),
            )
            .add_systems(
                Update,
                (
                    open::open_panel,
                    open::bind_panel,
                    open::answer_tabs,
                    open::notice_closed,
                    open::show_tabs,
                    open::tell_open,
                    side::answer_panel,
                    cast::answer_cast,
                    rows::draw_rows,
                    side::show_side,
                    cast::show_cast,
                    preview::show_preview,
                    refused::tell_refused,
                )
                    .chain(),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
    }
}

#[cfg(test)]
mod tests;
