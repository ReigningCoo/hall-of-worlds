//! The debug tool each entry needs permission for (`common::DebugTools`): an
//! entry not permitted isn't shown. Accounts needs none: it goes by the
//! account's role (`common::AccountRole`).

use shared::role::DebugTool;

use super::DebugAction;

impl DebugAction {
    pub(in crate::debug_menu) fn tool(self) -> Option<DebugTool> {
        Some(match self {
            Self::Accounts => return None,
            // Only this client, as Show Debug Info is.
            Self::ShowDebugInfo
            | Self::PlayTestMusic
            | Self::PlayTune
            | Self::PlayAllTunes
            | Self::SoundCues => DebugTool::ShowDebugInfo,
            Self::LightningNow => DebugTool::LightningNow,
            Self::SunsAndMoons => DebugTool::SunsAndMoons,
            // Only how this client draws, as Drawing States is.
            Self::DrawingStates | Self::OtherFloors => DebugTool::DrawingStates,
            Self::ItemPictures => DebugTool::ItemPictures,
            Self::ShowWidgets => DebugTool::ShowWidgets,
            Self::ViewPlanet => DebugTool::ViewPlanet,
            Self::TeleportMode => DebugTool::TeleportMode,
            // Travel, as Teleport to World's Hall of Worlds is.
            Self::TeleportToWorld | Self::ToTheWayInn => DebugTool::TeleportToWorld,
            Self::GodMode => DebugTool::GodMode,
            Self::Truesight => DebugTool::Truesight,
            Self::ChangeCreature => DebugTool::ChangeCreature,
            Self::GiveItem => DebugTool::GiveItem,
            Self::Vitals => DebugTool::Vitals,
            // Knowing herbs is learning, as skills are.
            Self::LearnSkills | Self::Herbs => DebugTool::LearnSkills,
            Self::Alignment => DebugTool::Alignment,
            Self::HasWon => DebugTool::HasWon,
            Self::KnowEveryRune => DebugTool::KnowRunes,
            Self::DialTheKey => DebugTool::DialKey,
            Self::CreateMob => DebugTool::CreateMob,
            Self::ExamineMob => DebugTool::ExamineMob,
            Self::FreezeMobs => DebugTool::FreezeMobs,
            Self::DetectMobs => DebugTool::DetectMobs,
            Self::RevealMap => DebugTool::RevealMap,
            Self::ForgetMap => DebugTool::ForgetMap,
            Self::RemakeSite => DebugTool::RemakeSite,
            Self::ChangeCellMode => DebugTool::ChangeCellMode,
            Self::PlaceFurniture => DebugTool::PlaceFurniture,
            Self::CreateCraftingBench => DebugTool::CreateCraftingBench,
            Self::OpenAllDoors => DebugTool::OpenAllDoors,
            Self::CloseAllDoors => DebugTool::CloseAllDoors,
            Self::KeyForThisDoor => DebugTool::KeyForThisDoor,
            // Under Show All Traps' permission.
            Self::ShowAllTraps | Self::ShowPuzzleParts => DebugTool::ShowAllTraps,
            Self::SetTrapHere => DebugTool::SetTrapHere,
            Self::WorldTime => DebugTool::WorldTime,
            Self::LightningStrikeHere => DebugTool::LightningStrikeHere,
            Self::FogHere => DebugTool::FogHere,
            Self::RelightDarkGate | Self::GatesHourOn | Self::GatesDayOn => DebugTool::DarkGates,
            Self::GeneratePoi => DebugTool::GeneratePoi,
            // Saved Areas go with Dev Area.
            Self::DevArea | Self::RegenerateDevArea | Self::SaveArea => DebugTool::DevArea,
        })
    }
}
