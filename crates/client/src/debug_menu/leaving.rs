//! Turning the debug tools' toggles and ways of clicking off as the player
//! goes: each the new server (or role) doesn't allow on being welcomed, as
//! nothing there could turn it off, and all of them back at the startup menu.
//! What is left on, the server is reminded of (`run.rs`, `entities`), so only
//! connecting again, or moving on with the same tools, does that.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::role::DebugTool;

use crate::common::{ClickMode, DebugTools, DetectMonsters, FreezeMobs, GodMode, Truesight};
use crate::connection::{BackAtStart, Welcomed};

/// Everything of the debug tools that stays on until turned off.
#[derive(SystemParam)]
pub(super) struct LeftOn<'w> {
    god: ResMut<'w, GodMode>,
    truesight: ResMut<'w, Truesight>,
    detect: ResMut<'w, DetectMonsters>,
    freeze: ResMut<'w, FreezeMobs>,
    mode: ResMut<'w, ClickMode>,
}

impl LeftOn<'_> {
    /// Turns off each that isn't one of `tools`.
    fn keep_only(&mut self, tools: DebugTools) {
        if !tools.may(DebugTool::GodMode) {
            self.god.set_if_neq(GodMode(false));
        }
        if !tools.may(DebugTool::Truesight) {
            self.truesight.set_if_neq(Truesight(false));
        }
        if !tools.may(DebugTool::DetectMobs) {
            self.detect.set_if_neq(DetectMonsters(false));
        }
        if !tools.may(DebugTool::FreezeMobs) {
            self.freeze.set_if_neq(FreezeMobs(false));
        }
        if tool_of(*self.mode).is_some_and(|tool| !tools.may(tool)) {
            *self.mode = ClickMode::Normal;
        }
    }
}

/// The debug tool a way of clicking is, if it is one (`PlaceOwn` is
/// everyone's, and `place_furniture` stops it).
fn tool_of(mode: ClickMode) -> Option<DebugTool> {
    match mode {
        ClickMode::Normal | ClickMode::PlaceOwn => None,
        ClickMode::Teleport => Some(DebugTool::TeleportMode),
        ClickMode::ChangeCell => Some(DebugTool::ChangeCellMode),
        ClickMode::PlaceMob => Some(DebugTool::CreateMob),
        ClickMode::PlaceFurniture => Some(DebugTool::PlaceFurniture),
        ClickMode::PlaceBench => Some(DebugTool::CreateCraftingBench),
    }
}

pub(super) fn keep_what_is_allowed(_: On<Welcomed>, tools: Res<DebugTools>, mut on: LeftOn) {
    on.keep_only(*tools);
}

pub(super) fn all_off_at_start(_: On<BackAtStart>, mut on: LeftOn) {
    on.keep_only(DebugTools::default());
}

#[cfg(test)]
mod tests;
