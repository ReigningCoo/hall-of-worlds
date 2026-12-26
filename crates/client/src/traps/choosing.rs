//! Choosing on the map for Disarm Trap (which trap) or Set Trap (where):
//! shown as on (the ability's green edge) with a bar saying what to do,
//! `TrapAim` kept in step for `dungeon_map`'s clicks. Esc stops it before
//! the system menu takes the key; moving stops it too.

use bevy::input::InputSystems;
use bevy::prelude::*;
use shared::ability::Ability;
use shared::id::Id;

use super::asks::TrapAim;
use super::set_panel::SetPanel;
use crate::common::{OpenPanels, ProgressAsk, ProgressFill};
use crate::dom::{DismissByEscape, DomInput};
use crate::player::{TakeStep, TravelTo};

/// The choosing bar's key.
const AIM_KEY: &str = "trap-aim";

/// What a cell chosen on the map is for.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Choosing {
    #[default]
    Off,
    /// The known trap to disarm.
    Disarm,
    /// Where to set carried `item`, perhaps after own trap `after`.
    Set { item: Id, after: Option<Id> },
}

/// Esc is taken once this frame's keys are read, and before the system menu
/// sees it.
pub(super) fn add(app: &mut App) {
    app.add_systems(
        PreUpdate,
        stop_choosing
            .after(InputSystems)
            .after(DismissByEscape)
            .before(DomInput::Front),
    );
}

/// While choosing: the ability shown as on (Set Trap's while its panel is up
/// too), `TrapAim` on, and a bar saying what to do.
pub(super) fn show_choosing(
    (choosing, panel): (Res<Choosing>, Res<SetPanel>),
    mut aim: ResMut<TrapAim>,
    mut panels: ResMut<OpenPanels>,
    mut asks: MessageWriter<ProgressAsk>,
) {
    if !choosing.is_changed() && !panel.is_changed() {
        return;
    }
    let disarming = *choosing == Choosing::Disarm;
    let setting = matches!(*choosing, Choosing::Set { .. }) || panel.open;
    OpenPanels::tell(&mut panels, Ability::DisarmTrap, disarming);
    OpenPanels::tell(&mut panels, Ability::SetTrap, setting);
    if !choosing.is_changed() {
        return;
    }
    aim.set_if_neq(TrapAim(*choosing != Choosing::Off));
    asks.write(match *choosing {
        Choosing::Off => ProgressAsk::Cancel(AIM_KEY.to_owned()),
        Choosing::Disarm => ProgressAsk::open(
            AIM_KEY,
            "Click or tap a trap to disarm",
            ProgressFill::Share(0.0),
        ),
        Choosing::Set { .. } => ProgressAsk::open(
            AIM_KEY,
            "Click or tap where to set it",
            ProgressFill::Share(0.0),
        ),
    });
}

/// `dungeon_map` turned `TrapAim` off on taking a click: choosing is over.
pub(super) fn follow_aim(aim: Res<TrapAim>, mut choosing: ResMut<Choosing>) {
    if aim.is_changed() && !aim.0 && *choosing != Choosing::Off {
        *choosing = Choosing::Off;
    }
}

/// Esc stops choosing, before the system menu takes the key; a step or a
/// journey stops it too.
fn stop_choosing(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut choosing: ResMut<Choosing>,
    (mut steps, mut travel): (MessageReader<TakeStep>, MessageReader<TravelTo>),
) {
    let moved = steps.read().count() + travel.read().count() > 0;
    if *choosing == Choosing::Off {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        keys.clear_just_pressed(KeyCode::Escape);
        *choosing = Choosing::Off;
    } else if moved {
        *choosing = Choosing::Off;
    }
}

#[cfg(test)]
mod tests;
