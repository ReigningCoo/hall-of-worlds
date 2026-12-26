//! Shared building blocks that every other client module may use.
//!
//! Keep this small: only types that genuinely need to be shared between
//! feature modules belong here. See `docs/context/client/common.md`.

mod acting;
mod broken_gates;
pub(crate) mod browser;
mod characters;
pub mod controls;
mod floors;
mod herbs;
mod hosting;
mod hover;
mod kind_words;
mod local_time;
mod login;
mod lying;
mod other_floor_looks;
mod quest_colours;
pub mod seat;
pub use controls::{Action, Binding, Controls, Group, Mods};
mod preferences;
mod servers;
pub use floors::{FirstFloor, OtherLevels};
pub use herbs::{FruitShowcase, FungusShowcase, HerbShowcase, HerbTable, VegetableShowcase};
pub use hosting::{CAN_HOST, Hosting, Lockdown};
pub use other_floor_looks::OtherFloorLooks;
#[cfg(not(target_arch = "wasm32"))]
pub use preferences::client_file;
pub use preferences::{
    ChatPrefs, CombatPrefs, CreateMobPrefs, DevAreaPrefs, InterfaceSize, Preferences,
};
pub use servers::{ChosenServer, HomeServer, SavedServer};

use bevy::prelude::*;

mod account_role;
mod action_tick;
pub mod asset_file;
mod audio;
mod bench_ghost;
mod benches;
mod bonus_words;
mod clock;
mod coins;
pub mod companions;
mod creatures;
mod debug;
mod difficulty;
mod display;
mod door_signs;
mod drawn_ground;
mod dungeon;
#[cfg(test)]
pub mod esc_for_test;
mod fab;
mod facing;
mod footfall;
mod fungus_name;
mod graphics;
mod group;
mod hall_bend;
mod item_text;
mod items;
mod lightning;
mod map;
mod map_marks;
mod missiles;
mod model_material;
mod open_panels;
mod own_ability;
mod pointer;
mod progress;
mod rivers;
mod roads;
mod runes;
mod sepia;
mod shots;
mod sky;
mod sneaking;
mod spell_cast;
mod spell_icon;
mod states;
mod step_pad;
mod sun_caster;
mod target;
mod token;
mod token_glow;
mod token_model;
mod trading;
mod view;
mod vitals;
mod wild_heights;
mod window;
#[cfg(not(target_arch = "wasm32"))]
mod window_follow;
mod window_open;
#[cfg(not(target_arch = "wasm32"))]
mod window_save;
mod wording;
mod world;

pub use account_role::{AccountRole, OpenAccounts};
pub use acting::{Acting, Breathing};
pub use action_tick::{ServerTick, take_clock};
pub use audio::{AudioPrefs, SoundChannel, SoundCue, SoundHeard, SoundMarkers, SoundSwitches};
pub use bench_ghost::{BenchGhost, PlacingGhost};
pub use benches::{BenchHere, Benches, front_cell, nearest_cell};
pub use bonus_words::{amount_of, bonus_line, does_words, effect_lines, stat_words, written};
pub use broken_gates::{Astrolabe, BrokenGates, DarkGateHere, OwnEndgame, UseAstrolabe};
#[cfg(target_os = "ios")]
pub use browser::open_waiting_pages;
pub use browser::{open_in_browser, open_login_page};
pub use characters::{CharacterChoice, CharacterSelect, CurrentCharacter, PlayFor, PlayableHere};
pub use clock::{CropGrowthShift, GameClock, HerbGrowthShift, NIGHT_LIGHT, ServerClock};
#[cfg(test)]
pub use coins::Metal;
pub use coins::{CoinPiece, coin_pieces, coins_words, show_coins};
pub use creatures::{
    AbilitiesPage, Asleep, AtStage, Attacked, CarryLimit, CharacterRefused, Companioned, Dressing,
    EscortGait, Flies, Gripping, MakesCharacters, MakingCharacter, Occupied, Other, PlayerGait,
    PlayerMoveCost, PlayerSize, PlayerSpeed, Rummaging, SkillsPage, Sneaks, SpellsPage,
    SpentEnergy, TimeFree, WorkEnergy,
};
pub use debug::{
    CreateMobOrder, DebugInfo, DebugTools, DetectMonsters, FreezeMobs, FurnitureClicked, GodMode,
    InspectedMob, TeleportToWorldAsked, Truesight,
};
pub use difficulty::{IRONMAN_QUESTION, PlayDifficulty, difficulty_words};
pub use display::{
    DisplayChoice, DisplayInUse, DisplayMode, RememberWindow, Resolution, WindowPrefs, resolutions,
};
pub use door_signs::DoorSigns;
pub use drawn_ground::{DrawOrigin, DrawnGround, GroundShade};
pub use dungeon::CurrentDungeon;
pub use fab::*;
pub use facing::{FaceTowards, Facing, PlayerCone, PlayerField, PointedAtMap};
pub use footfall::Footfall;
pub use fungus_name::{fungus_key_name, fungus_name, item_name, kind_name};
pub use graphics::*;
#[cfg(test)]
pub(crate) use group::tests::{led_group, member};
pub use group::{OpenGroupPanel, OwnGroup};
pub use hall_bend::HallBend;
pub use hover::{HoverName, HoveredInSky, HoveredOnMap, StaffMark, poi_name, words};
pub use item_text::{DroppedOnText, HeldOverText, KnownItem, KnownItems, TakesItemText};
pub use items::{
    BandShift, GROUND, GaveItem, HeldGift, HeldOverGifts, HeldStock, HoveredBag, HoveredLoad,
    NO_QUALITY_NAME, OpenLantern, StockCell, TakesGifts, TookItem, condition_colour,
    quality_colour,
};
pub use kind_words::kinds_words;
pub use lightning::{BoltStruck, Lightning, LightningStrike};
pub use local_time::{local_date_time, local_hour_minute, unix_now};
pub use login::{AccountDiscord, AccountEmail, LoggingIn, LoginChoice, LoginProvider};
pub use lying::{Abed, BED_TOP_SHARE, Fallen, KnockedOut, Lying, Vanishing};
#[cfg(not(target_arch = "wasm32"))]
pub use map::in_map_measure;
pub use map::{
    Clickable, LANTERN_COLOUR, LightSource, MapPosition, Portal, SharesSight, SmoothPosition,
    SpotPosition, WorldReturn,
};
pub use map_marks::{MapMarks, in_cells, in_points, mark_name, near_way_round, point_at};
pub use missiles::Missiles;
pub use model_material::{ModelMaterial, ModelRadiance, ModelsLitBy, lit_material, model_material};
pub use open_panels::{HeldRefusal, OpenPanels};
pub use own_ability::OwnAbility;
pub use pointer::{
    PointerOverride, PointerPosition, PointerSystems, TouchGesture, UiPointer, in_interface,
    interface_area,
};
pub use progress::{ProgressAsk, ProgressFill, ProgressStack};
pub use quest_colours::{QUEST_BLUE, QUEST_GREY, QUEST_ORANGE, QUEST_RED, QUEST_YELLOW};
pub use rivers::NearRivers;
pub use roads::KnownRoads;
pub use runes::rune_picture;
pub use sepia::{MEMORY_SHADE, lightness, remembered, sepia, sepia_linear};
pub use shots::{AimedAt, InFlight, ShotAim, Shots};
pub use sky::SkyNow;
use sky::update_sky;
pub use sneaking::{DetectingTraps, MobAlert, Searching, Sneaking};
pub use spell_cast::{affords, can_cast_spell, in_inn};
pub use spell_icon::{MAGIC_ICON, spell_icon};
pub use states::{ClickMode, GameView, LoadingStep, ServerStatus, Session};
pub use step_pad::{PadButton, PadSteps};
pub use sun_caster::{CASTER_LAYER, CasterMaterial};
pub use target::Target;
pub use token::{Attitude, Icon, Token, TokenSize};
pub use token_glow::{TokenGlow, VoidSkin};
pub use token_model::{ATTRIBUTE_BODY_PART, FlashArea, ModelMeshes, Rig, TokenModel, rig, wield};
pub use trading::*;
pub use view::{ViewFacing, ViewStats, ViewTurn};
pub use vitals::{BottomHud, OwnVitals, ToldVitals, VitalsCircle};
pub use wild_heights::{DRAWN_PER_16TH, WildCellHeights};
pub use window::{InBackground, KeepDrawing, frame_settings};
pub use wording::Wording;
pub use world::{CurrentWorld, KnownPois, WorldChanged};

pub struct CommonPlugin;

impl Plugin for CommonPlugin {
    fn build(&self, app: &mut App) {
        let preferences = preferences::load_preferences();
        window_open::open_as_saved(app, &preferences.window);
        app.init_resource::<ChosenServer>()
            .init_resource::<ServerTick>()
            .init_resource::<Missiles>()
            .init_resource::<HomeServer>()
            .insert_resource(DisplayInUse(preferences.window.display))
            .insert_resource(frame_settings(true, &preferences.graphics))
            .init_resource::<RememberWindow>()
            .insert_resource(preferences);
        app.insert_resource(ClearColor(Color::BLACK))
            .init_resource::<Wording>()
            .init_resource::<SoundSwitches>()
            .init_resource::<KeepDrawing>()
            .init_resource::<InBackground>()
            .init_resource::<OwnVitals>()
            .init_resource::<BottomHud>()
            .init_resource::<VitalsCircle>()
            .init_resource::<HoveredOnMap>()
            .init_resource::<HoveredInSky>()
            .init_resource::<Target>()
            .init_resource::<AccountRole>()
            .add_message::<OpenAccounts>()
            .init_resource::<PadSteps>()
            .add_message::<Attacked>()
            .init_resource::<OwnAbility>()
            .init_resource::<LoadingStep>()
            .init_resource::<CurrentDungeon>()
            .init_resource::<Benches>()
            .init_resource::<BenchHere>()
            .init_resource::<OtherLevels>()
            .init_resource::<OtherFloorLooks>()
            .init_resource::<FirstFloor>()
            .init_resource::<WorldReturn>()
            .init_resource::<ServerStatus>()
            .init_resource::<Session>()
            .init_resource::<Hosting>()
            .init_resource::<Lockdown>()
            .init_resource::<HerbTable>()
            .init_resource::<HerbShowcase>()
            .init_resource::<FruitShowcase>()
            .init_resource::<VegetableShowcase>()
            .init_resource::<FungusShowcase>()
            .init_resource::<PlayDifficulty>()
            .init_state::<GameView>()
            .init_resource::<GameClock>()
            .init_resource::<HerbGrowthShift>()
            .init_resource::<CropGrowthShift>()
            .init_resource::<ServerClock>()
            .add_message::<WorldChanged>()
            .add_message::<LightningStrike>()
            .add_message::<TeleportToWorldAsked>()
            .add_message::<FurnitureClicked>()
            .init_resource::<BenchGhost>()
            .add_message::<BoltStruck>()
            .add_message::<DroppedOnText>()
            .init_resource::<KnownItems>()
            .init_resource::<HeldOverText>()
            .init_resource::<SkyNow>()
            .init_resource::<Lightning>()
            .init_resource::<ViewStats>()
            .init_resource::<ViewFacing>()
            .init_resource::<ViewTurn>()
            .init_resource::<ClickMode>()
            .init_resource::<WildCellHeights>()
            .init_resource::<DrawnGround>()
            .init_resource::<HallBend>()
            .init_resource::<NearRivers>()
            .init_resource::<Sneaking>()
            .init_resource::<OpenPanels>()
            .init_resource::<CarryLimit>()
            .init_resource::<MakingCharacter>()
            .init_resource::<CharacterRefused>()
            .init_resource::<CharacterSelect>()
            .init_resource::<PlayFor>()
            .init_resource::<PlayableHere>()
            .add_message::<CharacterChoice>()
            .init_resource::<LoggingIn>()
            .init_resource::<AccountEmail>()
            .init_resource::<AccountDiscord>()
            .add_message::<LoginChoice>()
            .init_resource::<MakesCharacters>()
            .add_systems(Last, preferences::save_preferences)
            .add_systems(Startup, window_open::maximise_as_saved)
            .add_systems(
                PreUpdate,
                update_sky.run_if(resource_exists::<CurrentWorld>),
            );
        creatures::register(app);
        debug::register(app);
        facing::register(app);
        fab::register(app);
        pointer::register(app);
        shots::register(app);
        #[cfg(not(target_arch = "wasm32"))]
        window::register(app);
    }
}

#[cfg(test)]
mod tests;
