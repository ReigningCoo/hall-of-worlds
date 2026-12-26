//! Calling off the player's ability while it winds up: Esc, or moving (owner,
//! 2026-11-07); and walking into reach for one (Esc too), and choosing where
//! to shoot (`common::ShotAim`). Once it has landed there is nothing to call
//! off, and Esc opens the menu as usual.

use bevy::input::InputSystems;
use bevy::prelude::*;
use shared::combat::CANCEL_PENALTY;
use shared::protocol::ClientMessage;

use super::manual::Manual;
use crate::common::{OwnAbility, ShotAim, WorkEnergy};
use crate::connection::ToServer;
use crate::debug_menu::DebugMenu;
use crate::dom::{DismissByEscape, DomInput};
use crate::minimap::FullMap;
use crate::player::{StopApproach, TakeStep, TravelTo, Walking};
use crate::system_menu::SystemMenu;

/// Esc is taken once this frame's keys are read, and before the system menu
/// sees it.
pub(super) fn add(app: &mut App) {
    app.add_systems(
        PreUpdate,
        cancel_by_escape
            .after(InputSystems)
            .after(DismissByEscape)
            .before(DomInput::Front),
    );
}

/// Calls it off: the server is asked, the player's energy here comes back but
/// for the penalty, and the bar's wait is over then too.
fn cancel(
    now: f64,
    own: &mut OwnAbility,
    to_server: &mut MessageWriter<ToServer>,
    work: &mut MessageWriter<WorkEnergy>,
) {
    to_server.write(ToServer(ClientMessage::CancelAbility));
    work.write(WorkEnergy::CalledOff {
        penalty: CANCEL_PENALTY,
    });
    own.lands = now;
    own.ready = own.ready.min(now);
}

/// Esc while winding up calls it off instead of opening the menu (unless
/// something Esc closes is open), and so does Esc while walking into reach
/// for one, forgetting what was chosen by hand. Before the system menu takes
/// input.
#[allow(clippy::too_many_arguments)]
fn cancel_by_escape(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    time: Res<Time>,
    menu: Res<SystemMenu>,
    debug_menu: Res<DebugMenu>,
    full_map: Res<FullMap>,
    mut own: ResMut<OwnAbility>,
    (mut manual, mut stop): (ResMut<Manual>, MessageWriter<StopApproach>),
    mut to_server: MessageWriter<ToServer>,
    mut work: MessageWriter<WorkEnergy>,
    mut aim: ResMut<ShotAim>,
) {
    let now = time.elapsed_secs_f64();
    let open = menu.is_open() || debug_menu.open || full_map.open;
    let approaching = manual.approaching.is_some();
    let busy = own.is_winding_up(now) || approaching || aim.0;
    if open || !busy || !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    keys.clear_just_pressed(KeyCode::Escape);
    if aim.0 {
        aim.0 = false;
        return;
    }
    if approaching {
        stop.write(StopApproach);
        manual.forget();
    }
    if own.is_winding_up(now) {
        cancel(now, &mut own, &mut to_server, &mut work);
    }
}

/// A step or a journey asked for takes the place of any ability: one chosen
/// by hand is forgotten, one asked for and still waiting on the server is
/// taken back, and one winding up is called off, so the player can move away;
/// choosing where to shoot stops too.
pub(super) fn cancel_by_moving(
    (mut steps, mut walking): (MessageReader<TakeStep>, MessageReader<Walking>),
    mut journeys: MessageReader<TravelTo>,
    time: Res<Time>,
    mut own: ResMut<OwnAbility>,
    (mut manual, mut aim): (ResMut<Manual>, ResMut<ShotAim>),
    mut to_server: MessageWriter<ToServer>,
    mut work: MessageWriter<WorkEnergy>,
) {
    let moving = steps.read().count() + walking.read().count() + journeys.read().count() > 0;
    if !moving {
        return;
    }
    let now = time.elapsed_secs_f64();
    manual.forget();
    if aim.0 {
        aim.0 = false;
    }
    if now < own.asked_until {
        to_server.write(ToServer(ClientMessage::WithdrawAbility));
        own.asked_until = 0.0;
    }
    if own.is_winding_up(now) {
        cancel(now, &mut own, &mut to_server, &mut work);
    }
}

#[cfg(test)]
mod tests;
