//! Traps on the client (traps plan PR 7): the traps the player knows on
//! their level (`KnownTraps`, which `dungeon_map` draws and names), Disarm
//! Trap and Set Trap from the bar (choosing a trap or a place on the map,
//! Set Trap's panel linking into a sequence), and safeties worked by a
//! click or tap. See `docs/context/client/traps.md`.

use bevy::prelude::*;

use crate::common::FabSystems;
use crate::connection::{ForgetOn, OtherCharacter};
use crate::dom::DomInput;

mod asks;
mod choosing;
mod disarm;
mod fab;
mod known;
mod pending;
mod picked;
mod place;
mod safety;
mod set_panel;
mod use_ability;

pub use asks::{SafetyClicked, TrapAim, TrapPicked, UseTrapAbility};
pub use known::KnownTraps;

pub struct TrapsPlugin;

impl Plugin for TrapsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KnownTraps>()
            .init_resource::<TrapAim>()
            .init_resource::<choosing::Choosing>()
            .init_resource::<set_panel::SetPanel>()
            .init_resource::<pending::Pending>()
            .forget_on::<OtherCharacter, choosing::Choosing>()
            .forget_on::<OtherCharacter, set_panel::SetPanel>()
            .forget_on::<OtherCharacter, pending::Pending>()
            .add_message::<UseTrapAbility>()
            .add_message::<TrapPicked>()
            .add_message::<SafetyClicked>()
            .add_systems(Startup, set_panel::spawn_panel)
            // Before the system menu sees Esc.
            .add_systems(PreUpdate, choosing::stop_choosing.before(DomInput::Front))
            .add_systems(
                Update,
                (
                    known::take_traps,
                    use_ability::use_trap_abilities,
                    (picked::take_picked, choosing::follow_aim).chain(),
                    choosing::show_choosing,
                    safety::take_safety_clicks,
                    pending::send_pending,
                    set_panel::answer_panel,
                    set_panel::show_panel,
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    fab::find_traps.in_set(FabSystems::Find),
                    (fab::offer_disarm, fab::offer_safety, fab::offer_set)
                        .in_set(FabSystems::Answer),
                    (fab::disarm_chosen, fab::safety_chosen, fab::set_chosen)
                        .before(safety::take_safety_clicks)
                        .before(set_panel::show_panel),
                ),
            );
    }
}
