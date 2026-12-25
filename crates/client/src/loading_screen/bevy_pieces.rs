//! Bevy's `DefaultPlugins` added in pieces, so that on the web the browser
//! can draw the page between them (`build_steps`). Natively the pieces are
//! simply added one after another: the same plugins in the same order as
//! `DefaultPlugins` adds them.
//!
//! The pieces take plugins from the front of `DefaultPlugins` by type, in its
//! order (`bevy_internal`'s `default_plugins.rs`); the last piece adds what is
//! left of the group with those turned off. A plugin a build doesn't have (by
//! target or Bevy's features) is skipped. If Bevy adds a plugin in the middle
//! of the group, list it here in its place: unlisted, it would only be added
//! with the rest at the end.

use std::cell::RefCell;
use std::rc::Rc;

use bevy::app::{PanicHandlerPlugin, PluginGroupBuilder, TaskPoolPlugin};
use bevy::diagnostic::{DiagnosticsPlugin, FrameCountPlugin};
use bevy::input::InputPlugin;
use bevy::input_focus::{InputDispatchPlugin, InputFocusPlugin};
use bevy::log::LogPlugin;
use bevy::prelude::*;
use bevy::time::TimePlugin;

use super::build_steps::Step;

/// The plugins `main` sets up itself, put in their places.
pub struct BevySettings {
    pub log: LogPlugin,
    pub window: WindowPlugin,
    pub asset: AssetPlugin,
}

/// Turns one taken plugin off in what is left of `DefaultPlugins`.
type TurnOff = fn(PluginGroupBuilder) -> PluginGroupBuilder;

fn turn_off<T: Plugin>(group: PluginGroupBuilder) -> PluginGroupBuilder {
    group.disable::<T>()
}

/// Adds plugins from `DefaultPlugins` one by one, remembering which.
struct Taker<'a> {
    app: &'a mut App,
    defaults: PluginGroupBuilder,
    taken: &'a mut Vec<TurnOff>,
}

impl Taker<'_> {
    /// Adds `plugin` (set up as wanted) if `DefaultPlugins` has its type.
    fn set<T: Plugin>(&mut self, plugin: T) -> &mut Self {
        if self.defaults.contains::<T>() {
            self.app.add_plugins(plugin);
            self.taken.push(turn_off::<T>);
        }
        self
    }

    /// Adds the plugin as `DefaultPlugins` would make it, if it has it.
    fn take<T: Plugin + Default>(&mut self) -> &mut Self {
        self.set(T::default())
    }
}

/// One step adding a piece: `pick` takes its plugins.
fn piece(
    mark: &'static str,
    taken: &Rc<RefCell<Vec<TurnOff>>>,
    pick: impl FnOnce(&mut Taker) + 'static,
) -> Step {
    let taken = taken.clone();
    Step::new(mark, move |app| {
        let mut taken = taken.borrow_mut();
        pick(&mut Taker {
            app,
            defaults: DefaultPlugins.build(),
            taken: &mut taken,
        });
    })
}

/// The renderer as Bevy sets it up, but taking graphics memory in blocks of 8 to
/// 64 MB, not 128 to 256: about 1 GB less in The Way Inn, at the same speed. The
/// web's is the browser's to share out.
fn render_plugin() -> bevy::render::RenderPlugin {
    use bevy::render::settings::{MemoryHints, RenderCreation, WgpuSettings};
    let mut settings = WgpuSettings::default();
    if cfg!(not(target_arch = "wasm32")) {
        settings.memory_hints = MemoryHints::MemoryUsage;
    }
    bevy::render::RenderPlugin {
        render_creation: RenderCreation::Automatic(Box::new(settings)),
        ..default()
    }
}

/// Bevy's plugins in steps of about 100 to 250 ms each on the web (as
/// measured in `docs/context/optimisations.md`), each step marked.
pub fn bevy_steps(settings: BevySettings) -> Vec<Step> {
    let BevySettings { log, window, asset } = settings;
    let taken = Rc::new(RefCell::new(Vec::new()));
    let rest = taken.clone();
    vec![
        piece("how-bevy-1", &taken, move |t| {
            t.take::<PanicHandlerPlugin>()
                .set(log)
                .take::<TaskPoolPlugin>();
            t.take::<FrameCountPlugin>().take::<TimePlugin>();
            t.take::<TransformPlugin>().take::<DiagnosticsPlugin>();
            t.take::<InputPlugin>();
        }),
        piece("how-bevy-2", &taken, move |t| {
            t.take::<InputFocusPlugin>().take::<InputDispatchPlugin>();
            t.set(window).take::<bevy::a11y::AccessibilityPlugin>();
            #[cfg(not(target_arch = "wasm32"))]
            t.take::<bevy::app::TerminalCtrlCHandlerPlugin>();
            t.set(asset);
            t.take::<bevy::world_serialization::WorldSerializationPlugin>();
            t.take::<bevy::scene::ScenePlugin>();
            t.take::<bevy::winit::WinitPlugin>();
            // The renderer starts before the window is made (`page_canvas`).
            #[cfg(target_arch = "wasm32")]
            super::page_canvas::lend_canvas(t.app);
            t.set(render_plugin());
        }),
        piece("how-bevy-3", &taken, |t| {
            t.take::<ImagePlugin>().take::<bevy::mesh::MeshPlugin>();
            t.take::<bevy::camera::CameraPlugin>();
            t.take::<bevy::light::LightPlugin>();
            #[cfg(not(target_arch = "wasm32"))]
            t.take::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>();
            t.take::<bevy::core_pipeline::CorePipelinePlugin>();
        }),
        piece("how-bevy-4", &taken, |t| {
            t.take::<bevy::post_process::PostProcessPlugin>();
            t.take::<bevy::anti_alias::AntiAliasPlugin>();
            t.take::<bevy::sprite::SpritePlugin>();
            t.take::<bevy::sprite_render::SpriteRenderPlugin>();
            t.take::<bevy::clipboard::ClipboardPlugin>();
            t.take::<bevy::text::TextPlugin>()
                .take::<bevy::ui::UiPlugin>();
            t.take::<bevy::ui_render::UiRenderPlugin>();
            t.take::<bevy::gltf::GltfPlugin>()
                .take::<bevy::pbr::PbrPlugin>();
        }),
        piece("how-bevy-5", &taken, |t| {
            t.take::<bevy::audio::AudioPlugin>();
        }),
        // The rest (gamepads, animation, gizmos, states, widgets, picking).
        Step::new("how-bevy-plugins", move |app| {
            let mut group = DefaultPlugins.build();
            for turn_off in rest.borrow().iter() {
                group = turn_off(group);
            }
            app.add_plugins(group);
        }),
    ]
}
