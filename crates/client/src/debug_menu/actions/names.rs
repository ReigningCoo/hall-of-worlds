//! What each debug menu entry is called, as the menu lists it.

use super::DebugAction;

impl DebugAction {
    /// The entry's name in the menu (and the user documentation), without the
    /// "..." of one that opens something (`label`).
    pub(in crate::debug_menu) fn name(self) -> &'static str {
        match self {
            Self::Accounts => "Accounts",
            Self::ChangeCellMode => "Change Cell Mode",
            Self::ChangeCreature => "Change Creature",
            Self::CloseAllDoors => "Close All Doors",
            Self::CreateMob => "Create Mob",
            Self::DetectMobs => "Detect Mobs",
            Self::DevArea => "Dev Area",
            Self::DrawingStates => "Drawing States",
            Self::ForgetMap => "Forget Map",
            Self::FreezeMobs => "Freeze Mobs",
            Self::GatesDayOn => "Gates a Day On",
            Self::GatesHourOn => "Gates an Hour On",
            Self::GeneratePoi => "Generate POI",
            Self::GiveItem => "Give Item",
            Self::GodMode => "God Mode",
            Self::HasWon => "Has Won",
            Self::ExamineMob => "Examine Mob",
            Self::ItemPictures => "Item Pictures",
            Self::KeyForThisDoor => "Key for This Door",
            Self::LearnSkills => "Learn Skills",
            Self::Herbs => "Herbs",
            Self::Alignment => "Alignment",
            Self::LightningNow => "Lightning Now",
            Self::LightningStrikeHere => "Lightning Strike Here",
            Self::FogHere => "Fog Here",
            Self::OpenAllDoors => "Open All Doors",
            Self::OtherFloors => "Other Floors",
            Self::PlaceFurniture => "Place Furniture",
            Self::PlayTestMusic => "Play Test Music",
            Self::PlayTune => "Play Tune",
            Self::PlayAllTunes => "Play All Tunes",
            Self::SoundCues => "Sound Cues",
            Self::CreateCraftingBench => "Create Crafting Bench",
            Self::RegenerateDevArea => "Regenerate Dev Area",
            Self::RelightDarkGate => "Relight Dark Gate",
            Self::RemakeSite => "Remake Site",
            Self::RevealMap => "Reveal Map",
            Self::SaveArea => "Save Area",
            Self::SetTrapHere => "Set Trap Here",
            Self::ShowAllTraps => "Show All Traps",
            Self::ShowDebugInfo => "Show Debug Info",
            Self::ShowPuzzleParts => "Show Puzzle Parts",
            Self::ShowWidgets => "Show Widgets",
            Self::SunsAndMoons => "Suns and Moons",
            Self::TeleportMode => "Teleport Mode",
            Self::TeleportToWorld => "Teleport to World",
            Self::ToTheWayInn => "To The Way Inn",
            Self::Truesight => "Truesight",
            Self::ViewPlanet => "View Planet",
            Self::Vitals => "Vitals",
            Self::WorldTime => "World Time",
        }
    }
}
