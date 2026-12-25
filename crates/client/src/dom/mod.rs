//! The interface as markup: HTML's look with XML's closing rule, no CSS and
//! no scripts. Templates are checked strictly, built into Bevy UI nodes, and
//! changed by id through `Dom`. See `docs/context/client/dom.md`, and
//! `docs/context/design/interface.md` for the rules behind it.

mod attrs;
mod build;
mod change;
mod check;
mod control_cues;
mod controls;
mod dark;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod details;
mod dismiss;
mod error;
mod help_mark;
mod hold;
mod input;
mod later;
mod layout;
mod markup;
mod object_ability;
mod object_grid;
mod object_slot;
mod objects;
mod parts;
mod pictures;
mod popup;
mod restyle;
mod slot_edge;
mod strip;
mod surface_cues;
mod surfaces;
mod tag;
mod template;
mod theme;

use bevy::camera::visibility::VisibilitySystems;
use bevy::prelude::*;

pub use change::Dom;
#[cfg(test)]
pub(crate) use change::DomChange;
pub use controls::{UiEvent, UiValue};
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
pub(crate) use details::SummaryOf;
// (Only desktop Server Options' rows use it so far.)
pub use dismiss::DismissByEscape;
#[cfg_attr(not(desktop), allow(unused_imports))]
pub use help_mark::HelpAfter;
pub use hold::{Dropped, Hand, HeldItem, HeldObject, HeldOver, HeldThing, HeldWhat, HoldObjects};
pub use input::Hit;
#[cfg(test)]
pub use input::find_now;
#[cfg(test)]
pub(crate) use later::StartupDocumentsLater;
pub use later::{BuildAtOnce, BuildLater};
pub use object_ability::{
    AbilityCell, AbilityGridShown, AbilityMarks, AbilitySlotShown, AbilityThing, KnownAbilities,
    SlotPart,
};
pub use object_grid::{DrawObjects, GridAim, GridBox, GridShown, GridThing, ThingCell};
pub use object_slot::{SlotLook, SlotShown, SlotThing};
pub use parts::{AlwaysBars, Opaque, OwnPointer, Reach, Round, Solid};
pub use parts::{Document, DocumentOf, document, document_in};
pub use popup::{ClosePopups, KeptOpen};

/// Where documents spawned this frame are built and changes by id applied
/// (`PostUpdate`): a system spawning one to be built this frame goes
/// `.before` it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BuildDocuments;
pub use strip::{bottom_strip, top_strip};
pub use template::Template;
// What screens will use as they become markup: not all of it is yet.
#[allow(unused_imports)]
pub use {
    attrs::{Align, Attrs, Length, VAlign},
    check::{Checked, CheckedNode},
    error::{MarkupError, Place},
    input::{
        Click, ContextMenu, DomInput, Finder, PointerCapture, PointerEnter, PointerLeave, Press,
        Release, Wheel,
    },
    parts::Hovered,
    parts::{Canvas, Element, Inert},
    pictures::Pictures,
    popup::Popup,
    tag::Tag,
    theme::{Look, Theme},
};

/// For other modules' tests of their markup: an app that builds documents,
/// and the element with an id.
#[cfg(test)]
pub(crate) use build::tests::{app as test_app, find as test_find};

pub struct DomPlugin;

impl Plugin for DomPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<change::DomChange>()
            // (`sfx` makes it too: here for the panels' sound hooks wherever
            // documents are built.)
            .add_message::<crate::common::SoundCue>()
            .init_resource::<change::WaitingChanges>()
            .init_resource::<later::StartupDocumentsLater>()
            .init_resource::<later::Pace>()
            .add_systems(PostStartup, later::leave_for_later)
            .add_systems(First, later::begin_work)
            .add_systems(Last, later::end_work)
            .insert_resource(Theme::parchment())
            .init_resource::<Pictures>()
            // (`common` makes it too: here for an `object`'s items wherever
            // documents are built.)
            .init_resource::<crate::common::KnownItems>()
            .init_resource::<KnownAbilities>();
        change::ids::add(app);
        input::add(app);
        hold::add(app);
        popup::add(app);
        controls::add(app);
        details::add(app);
        dismiss::add(app);
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
        app
            // After `Update`, where documents are spawned and changed, and in
            // time to be laid out and seen this frame: before Bevy measures
            // words, before it passes visibility down, and before it works out
            // what is in front of what, or rows just built are not drawn for a
            // frame, or are behind their own panel, and a tap on them is lost.
            .add_systems(
                PostUpdate,
                (
                    // (First: a panel whose document went this frame is gone
                    // before one built in its place, with the same ids, is
                    // changed by them.)
                    (
                        surfaces::clear_surfaces,
                        build::build_documents,
                        later::build_later,
                        change::apply_changes,
                        surfaces::tidy_surfaces,
                    )
                        .chain()
                        .in_set(BuildDocuments),
                    (
                        restyle::restyle,
                        controls::follow_elements,
                        surfaces::follow_surfaces,
                        dark::follow_darkenings,
                        objects::show_objects,
                        object_grid::draw_object_grids.in_set(DrawObjects),
                        object_slot::draw_object_slots.in_set(DrawObjects),
                        slot_edge::fit_slot_edges.in_set(DrawObjects),
                        object_ability::draw_ability_grids.in_set(DrawObjects),
                        object_ability::draw_ability_slots.in_set(DrawObjects),
                    ),
                )
                    .chain()
                    .before(bevy::ui::UiSystems::Prepare)
                    .before(VisibilitySystems::VisibilityPropagate)
                    .before(bevy::ui::UiSystems::Stack),
            )
            .add_systems(
                PostUpdate,
                surface_cues::surface_cues.after(VisibilitySystems::VisibilityPropagate),
            )
            .add_systems(Update, control_cues::control_cues)
            .add_systems(
                PostUpdate,
                help_mark::place_help_marks
                    .after(restyle::restyle)
                    .before(bevy::ui::UiSystems::Layout),
            )
            .add_systems(
                PreUpdate,
                help_mark::pin_tips
                    .after(DomInput::Find)
                    .before(DomInput::Presses),
            );
    }
}
