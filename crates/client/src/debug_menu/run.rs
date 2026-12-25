//! Doing what the menu's entries say, and telling a new connection what dev
//! tools were on.

use bevy::prelude::*;
use shared::dark_gate::{RECOVERY_TICKS, RESPITE_TICKS};
use shared::hall::RUNES;
use shared::protocol::{ClientMessage, DevGates, DevMobTool, ServerMessage};

use super::{DebugAction, DebugMenu, OpenPanels};
use crate::common::{
    ClickMode, DebugInfo, DetectMonsters, FreezeMobs, GodMode, LightningStrike, Truesight,
};
use crate::connection::{FromServer, ToServer};
use crate::planet_view::ViewPlanet;

/// A new connection knows nothing of god mode, truesight or frozen mobs.
pub(super) fn remind_of_god_mode(
    mut from_server: MessageReader<FromServer>,
    god: Res<GodMode>,
    truesight: Res<Truesight>,
    freeze: Res<FreezeMobs>,
    mut to_server: MessageWriter<ToServer>,
) {
    for FromServer(message) in from_server.read() {
        if !matches!(message, ServerMessage::Welcome { .. }) {
            continue;
        }
        if god.0 {
            to_server.write(ToServer(ClientMessage::DevGodMode(true)));
        }
        if truesight.0 {
            to_server.write(ToServer(ClientMessage::DevTruesight(true)));
        }
        if freeze.0 {
            to_server.write(ToServer(ClientMessage::DevMobs(DevMobTool::Freeze(true))));
        }
    }
}

/// Turns one mode of clicking on or off; only one can be on.
fn toggled(mode: ClickMode, this: ClickMode) -> ClickMode {
    if mode == this {
        ClickMode::Normal
    } else {
        this
    }
}

/// Does what was chosen.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_actions(
    mut actions: MessageReader<DebugAction>,
    mut commands: Commands,
    mut detect: ResMut<DetectMonsters>,
    mut god: ResMut<GodMode>,
    mut truesight: ResMut<Truesight>,
    mut freeze: ResMut<FreezeMobs>,
    endgame: Res<crate::common::OwnEndgame>,
    mut mode: ResMut<ClickMode>,
    mut info: ResMut<DebugInfo>,
    mut open: ResMut<OpenPanels>,
    mut menu: ResMut<DebugMenu>,
    mut dom: crate::dom::Dom,
    nodes: Query<(), With<Node>>,
    (mut to_server, mut view_planet, mut lightning, mut accounts): (
        MessageWriter<ToServer>,
        MessageWriter<ViewPlanet>,
        MessageWriter<LightningStrike>,
        MessageWriter<crate::common::OpenAccounts>,
    ),
    (mut test_music, mut tunes): (
        MessageWriter<crate::music::PlayTestMusic>,
        MessageWriter<crate::music::PlayTunes>,
    ),
) {
    for &action in actions.read() {
        match action {
            DebugAction::Accounts => {
                accounts.write(crate::common::OpenAccounts);
            }
            DebugAction::ChangeCellMode => *mode = toggled(*mode, ClickMode::ChangeCell),
            DebugAction::DetectMobs => {
                detect.0 = !detect.0;
                to_server.write(ToServer(ClientMessage::DevDetectMonsters(detect.0)));
            }
            DebugAction::GodMode => {
                god.0 = !god.0;
                to_server.write(ToServer(ClientMessage::DevGodMode(god.0)));
            }
            DebugAction::Truesight => {
                truesight.0 = !truesight.0;
                to_server.write(ToServer(ClientMessage::DevTruesight(truesight.0)));
            }
            DebugAction::FreezeMobs => {
                freeze.0 = !freeze.0;
                let freeze = DevMobTool::Freeze(freeze.0);
                to_server.write(ToServer(ClientMessage::DevMobs(freeze)));
            }
            DebugAction::ForgetMap => {
                to_server.write(ToServer(ClientMessage::DevForgetMap));
            }
            DebugAction::RemakeSite => {
                to_server.write(ToServer(ClientMessage::DevForgetMapOnServer));
            }
            DebugAction::GeneratePoi => menu.open_submenu(),
            DebugAction::PlayAllTunes => {
                tunes.write(crate::music::PlayTunes::All);
            }
            DebugAction::KeyForThisDoor => {
                let ask = shared::protocol::DoorAsk::DevKey;
                to_server.write(ToServer(ClientMessage::Door(ask)));
            }
            DebugAction::OpenAllDoors | DebugAction::CloseAllDoors => {
                let open = action == DebugAction::OpenAllDoors;
                let ask = shared::protocol::DoorAsk::DevAll { open };
                to_server.write(ToServer(ClientMessage::Door(ask)));
            }
            DebugAction::ShowAllTraps => {
                let ask = shared::protocol::DevTraps::ShowAll;
                to_server.write(ToServer(ClientMessage::DevTraps(ask)));
            }
            DebugAction::ShowPuzzleParts => {
                let ask = shared::protocol::DevTraps::ShowParts;
                to_server.write(ToServer(ClientMessage::DevTraps(ask)));
            }
            DebugAction::RevealMap => {
                to_server.write(ToServer(ClientMessage::DevRevealMap));
            }
            DebugAction::ToTheWayInn => {
                to_server.write(ToServer(ClientMessage::DevToInn));
            }
            DebugAction::ShowDebugInfo => info.0 = !info.0,
            // Made again by `panels::kept_choices`.
            DebugAction::RegenerateDevArea => {}
            DebugAction::TeleportMode => *mode = toggled(*mode, ClickMode::Teleport),
            DebugAction::ViewPlanet => {
                view_planet.write(ViewPlanet { world: None });
            }
            DebugAction::LightningNow => {
                lightning.write(LightningStrike);
            }
            DebugAction::PlayTestMusic => {
                test_music.write(crate::music::PlayTestMusic);
            }
            DebugAction::LightningStrikeHere => {
                to_server.write(ToServer(ClientMessage::DevLightning));
            }
            DebugAction::FogHere => {
                to_server.write(ToServer(ClientMessage::DevFog));
            }
            DebugAction::RelightDarkGate => {
                to_server.write(ToServer(ClientMessage::DevGates(DevGates::Relight)));
            }
            DebugAction::GatesHourOn | DebugAction::GatesDayOn => {
                let ticks = match action {
                    DebugAction::GatesHourOn => RECOVERY_TICKS,
                    _ => RESPITE_TICKS,
                } as u32;
                to_server.write(ToServer(ClientMessage::DevGates(DevGates::Skip { ticks })));
            }
            DebugAction::HasWon => {
                let won = DevGates::Won(!endgame.won);
                to_server.write(ToServer(ClientMessage::DevGates(won)));
            }
            DebugAction::KnowEveryRune => {
                let every = endgame.runes.iter().count() == RUNES.len();
                let runes = DevGates::Runes(!every);
                to_server.write(ToServer(ClientMessage::DevGates(runes)));
            }
            DebugAction::DialTheKey => {
                to_server.write(ToServer(ClientMessage::DevGates(DevGates::DialKey)));
            }
            DebugAction::WorldTime | DebugAction::SunsAndMoons => {
                open.toggle(action, &mut commands, &mut dom, &nodes);
            }
            DebugAction::Alignment
            | DebugAction::ChangeCreature
            | DebugAction::CreateMob
            | DebugAction::DevArea
            | DebugAction::DrawingStates
            | DebugAction::OtherFloors
            | DebugAction::PlayTune
            | DebugAction::SoundCues
            | DebugAction::ExamineMob
            | DebugAction::GiveItem
            | DebugAction::LearnSkills
            | DebugAction::Herbs
            | DebugAction::PlaceFurniture
            | DebugAction::CreateCraftingBench
            | DebugAction::ItemPictures
            | DebugAction::ShowWidgets
            | DebugAction::TeleportToWorld
            | DebugAction::SetTrapHere
            | DebugAction::SaveArea
            | DebugAction::Vitals => open.open(action, &mut commands, &mut dom, &nodes),
        }
    }
}
