//! The game client as a library: `main` here is the one entry point for every
//! build. The desktop program (`main.rs`) and the browser (WebAssembly) build
//! call it; on Android, `#[bevy_main]` also makes the `android_main` the app's
//! GameActivity starts (the library built as a `cdylib` by
//! `cargo xtask package-android`).
//!
//! This file only creates the window and registers each feature module's
//! plugin. Game logic lives in the modules themselves.

mod abilities;
mod accounts_panel;
mod alchemy;
mod animation;
mod app_icon;
mod butcher;
mod character;
mod character_create;
mod character_select;
mod chat;
mod common;
mod companions;
mod connection;
mod cooking;
mod craft_panel;
mod crafting_bench;
mod damage_numbers;
mod debug_info;
mod debug_menu;
#[cfg(not(target_arch = "wasm32"))]
mod dev_tools;
mod dom;
mod dungeon_map;
mod effect_bar;
mod entities;
mod fab_menu;
mod fonts;
mod glassblowing;
mod ground;
mod group;
mod hall_view;
mod hover;
mod inn_glints;
mod inventory;
mod item_art;
mod item_popup;
mod item_text;
mod jewellery;
mod lantern;
mod leatherwork;
mod lightning;
mod loading_screen;
mod login;
mod map_marks;
mod minimap;
mod music;
mod notices;
mod phone;
mod place_furniture;
mod planet_view;
mod plants;
mod player;
mod pottery;
mod progress;
mod quest_log;
mod quests;
mod radiance;
mod repair;
mod site;
mod skills_page;
mod smithing;
mod sneak_eye;
mod sound;
mod spell_design;
mod spell_popup;
mod step_pad;
mod surface_style;
mod system_menu;
mod tailoring;
mod talk;
mod target;
mod touch;
mod tracked_quest;
mod trade;
mod traps;
mod tutorial;
mod ui;
mod view3d;
mod vitals;
mod widgets;
mod woodwork;
mod world_map;

use bevy::prelude::*;

/// Where Bevy loads assets from. Native debug builds use an `assets` folder
/// beside the executable if there is one (a copy made by `cargo xtask latest`),
/// and otherwise the source folder (an absolute path fixed at compile time), so
/// the debug executable finds them however and wherever it is started.
#[cfg(all(debug_assertions, desktop))]
fn asset_folder() -> String {
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("assets")))
        .filter(|folder| folder.is_dir());
    match beside {
        Some(folder) => folder.to_string_lossy().into_owned(),
        None => concat!(env!("CARGO_MANIFEST_DIR"), "/assets").to_string(),
    }
}

/// Where Bevy loads assets from: `assets` next to the executable (native) or
/// the page (web, copied there by Trunk). On Android Bevy reads them from the
/// APK's own assets instead, whatever this says.
#[cfg(not(all(debug_assertions, desktop)))]
fn asset_folder() -> String {
    "assets".to_string()
}

/// The iOS app's way in: its `main.m` (`mobile/ios/`) calls this, as Bevy's
/// `#[bevy_main]` adds an entry only for Android. `extern "C"` and
/// `no_mangle` keep the name as written, so C can find it in the library.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn main_rs() {
    main();
}

/// Builds and runs the game. On Android `#[bevy_main]` calls this from the
/// `android_main` it adds, once it has kept the `AndroidApp`.
#[bevy::prelude::bevy_main]
pub fn main() {
    // On the web, the page's loading bar says "Starting..." (and marks when).
    #[cfg(target_arch = "wasm32")]
    loading_screen::page_starting();
    let settings = loading_screen::BevySettings {
        // The web has no environment to read `LOG_LEVEL` from.
        #[cfg(not(target_arch = "wasm32"))]
        log: server::log_plugin(),
        #[cfg(target_arch = "wasm32")]
        log: default(),
        window: WindowPlugin {
            primary_window: Some(Window {
                title: "Hall of Worlds".into(),
                // In the browser, draw into the <canvas id="game"> in index.html.
                canvas: Some("#game".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        },
        asset: AssetPlugin {
            file_path: asset_folder(),
            // There are no `.meta` files, so don't look for one beside every asset
            // (on the web, each look is a request that fails with a 404).
            meta_check: bevy::asset::AssetMetaCheck::Never,
            ..default()
        },
    };

    // Marks between the steps and around plugins' `finish` (web only), for
    // the page's figures (`web/loader.js`). On the web the steps run with the
    // browser's turns between them, so the page keeps moving.
    let mut app = App::new();
    app.add_plugins(loading_screen::StartupMarks::First);
    let mut steps = loading_screen::bevy_steps(settings);
    steps.extend(game_steps());
    loading_screen::build_in_steps(app, steps);
}

/// The game's own plugins, in steps of about 100 to 250 ms each on the web.
fn game_steps() -> Vec<loading_screen::Step> {
    use loading_screen::Step;
    vec![
        // The two slowest to build (the fonts, `common`'s assets).
        Step::new("how-plugins-0", |app| {
            app.add_plugins((fonts::FontsPlugin, common::CommonPlugin));
        }),
        Step::new("how-plugins-1", |app| {
            app.add_plugins((
                connection::ConnectionPlugin,
                surface_style::SurfaceStylePlugin,
                touch::TouchPlugin,
                widgets::WidgetsPlugin,
                player::PlayerPlugin,
                view3d::View3dPlugin,
                world_map::WorldMapPlugin,
                dungeon_map::DungeonMapPlugin,
                site::SitePlugin,
                debug_menu::DebugMenuPlugin,
                minimap::MinimapPlugin,
                ui::UiPlugin,
                loading_screen::LoadingScreenPlugin,
            ));
        }),
        Step::new("how-plugins-2", |app| {
            app.add_plugins((
                dom::DomPlugin,
                plants::PlantsPlugin,
                login::LoginPlugin,
                character_select::CharacterSelectPlugin,
            ));
        }),
        Step::new("how-plugins-3", |app| {
            app.add_plugins((
                system_menu::SystemMenuPlugin,
                inventory::InventoryPlugin,
                character::CharacterPlugin,
                character_create::CharacterCreatePlugin,
                entities::EntitiesPlugin,
                ground::GroundPlugin,
                talk::TalkPlugin,
                item_art::ItemArtPlugin,
                planet_view::PlanetViewPlugin,
                hall_view::HallViewPlugin,
                item_text::ItemTextPlugin,
                vitals::VitalsPlugin,
                hover::HoverPlugin,
                target::TargetPlugin,
                abilities::AbilitiesPlugin,
            ));
        }),
        Step::new("how-plugins-4", |app| {
            app.add_plugins(skills_page::SkillsPagePlugin);
            app.add_plugins(alchemy::AlchemyPlugin);
            app.add_plugins(craft_panel::CraftPanelPlugin);
            app.add_plugins(spell_design::SpellDesignPlugin);
            app.add_plugins(cooking::CookingPlugin);
            app.add_plugins(woodwork::WoodworkPlugin);
            app.add_plugins(smithing::SmithingPlugin);
            app.add_plugins(leatherwork::LeatherworkPlugin);
            app.add_plugins(tailoring::TailoringPlugin);
            app.add_plugins(jewellery::JewelleryPlugin);
            app.add_plugins(glassblowing::GlassblowingPlugin);
            app.add_plugins(pottery::PotteryPlugin);
            app.add_plugins(repair::RepairPlugin);
            app.add_plugins(crafting_bench::CraftingBenchPlugin);
            app.add_plugins(butcher::ButcherPlugin);
            app.add_plugins(lantern::LanternPlugin);
            app.add_plugins(lightning::LightningPlugin);
            app.add_plugins(step_pad::StepPadPlugin);
            app.add_plugins(notices::NoticesPlugin);
            app.add_plugins(place_furniture::PlaceFurniturePlugin);
            app.add_plugins(tutorial::TutorialPlugin);
            app.add_plugins(effect_bar::EffectBarPlugin);
            app.add_plugins(fab_menu::FabMenuPlugin);
            app.add_plugins(progress::ProgressPlugin);
            app.add_plugins(accounts_panel::AccountsPanelPlugin);
            app.add_plugins(quests::QuestsPlugin);
            app.add_plugins(quest_log::QuestLogPlugin);
            app.add_plugins(trade::TradePlugin);
            app.add_plugins(chat::ChatPlugin);
            app.add_plugins(group::GroupPlugin);
            app.add_plugins(companions::CompanionsPlugin);
            app.add_plugins(debug_info::DebugInfoPlugin);
            app.add_plugins(tracked_quest::TrackedQuestPlugin);
            app.add_plugins(app_icon::AppIconPlugin);
            app.add_plugins(item_popup::ItemPopupPlugin);
            app.add_plugins(spell_popup::SpellPopupPlugin);
            app.add_plugins(map_marks::MapMarksPlugin);
            app.add_plugins(sound::SoundPlugin);
            app.add_plugins(music::MusicPlugin);
            app.add_plugins(sneak_eye::SneakEyePlugin);
            app.add_plugins(traps::TrapsPlugin);
            app.add_plugins(radiance::RadiancePlugin);
            app.add_plugins(phone::PhonePlugin);
            app.add_plugins(inn_glints::InnGlintsPlugin);
            app.add_plugins(animation::AnimationPlugin);
            app.add_plugins(damage_numbers::DamageNumbersPlugin);
        }),
        Step::new("how-app-built", |app| {
            // Native only: developer tools. (The embedded single-player server
            // is started by `connection`.)
            #[cfg(not(target_arch = "wasm32"))]
            app.add_plugins((
                dev_tools::DevToolsPlugin,
                // Started by `HOW_DEBUG_API`, if this build has it.
                server::debug_api::DebugApiPlugin { port_offset: 0 },
            ));
            app.add_plugins(loading_screen::StartupMarks::Last);
        }),
    ]
}
