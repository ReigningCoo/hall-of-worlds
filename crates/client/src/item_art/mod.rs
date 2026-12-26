//! Pictures of items, drawn once in 3D, a page of them at a time, and kept as images.
//! See `docs/context/client/item_art.md`.

mod armour;
mod backpack;
mod bag;
mod blade;
mod blank;
mod body;
mod bottle;
mod butchered;
mod cask;
mod character;
mod clothing;
mod coin;
mod colours;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod debug_api;
mod dish;
mod dye;
mod egg;
mod face_shape;
mod flour;
mod flying;
mod food;
mod foot_shape;
mod footwear;
mod fruit;
mod fungus;
mod furniture;
mod gem;
mod herb;
mod herb_pouch;
mod jewel_blank;
mod key;
mod keyring;
mod kiln_goods;
mod lace;
mod log;
mod looks;
mod model;
mod morph;
mod necklace;
mod ointment;
mod parcel;
mod part;
mod paste;
mod pet;
mod pouch;
mod powder;
mod ring;
mod salt;
#[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
mod save_picture;
mod sheath;
mod skin;
mod solids;
mod spoiled;
mod stock;
mod stock_glass;
mod tack;
mod tanning;
mod tool;
mod trap;
mod under;
mod vegetable;
mod vessel;
mod yeast;

use bevy::prelude::*;
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderSystems};
use bevy::time::common_conditions::on_real_timer;

pub use blank::BlankLook;
pub use blunt::BluntLook;
pub use bottle::{
    BottleLook, Glass as BottleGlass, LiquidLook, LiquidMotion, MASK_PIXELS as LIQUID_MASK_PIXELS,
    Shape as BottleShape, Stopper as BottleStopper, liquid_motion,
};
pub use butchered::ButcheredLook;
pub use cask::{CaskMesh, cask_mesh, cask_radius_share, height_of as cask_height};
pub use character::{at_own_size, character_look, character_look_at, portrait_look};
pub use clothing::ClothingLook;
pub use colours::Colours;
pub use dish::DishLook;
pub use egg::EggLook;
pub use flour::FlourLook;
pub use flying::flying_pieces;
pub use footwear::FootwearLook;
pub use fruit::{FRUIT_VARIANTS, FruitItemLook};
pub use fungus::{FungusItemLook, fungus_one};
pub use herb::HerbLook;
pub use jewel_blank::JewelBlankLook;
pub use key::KeyLook;
pub use lace::LaceLook;
pub use log::{GROUND_DETAIL, LOG_LENGTH, LOG_RADIUS, LogMesh, log_mesh};
pub use looks::{
    ArmsLook, BladeLook, FeetLook, HandsLook, HeadLook, LegsLook, NeckLook, SetLook, ShouldersLook,
    TorsoLook, WaistLook,
};
pub use model::CreatureModels;
#[cfg(test)]
pub(crate) use model::rig_for_tests;
#[cfg(test)]
pub(crate) use model::rig_of_layout_for_tests;
pub use morph::{MORPH_STEPS, MorphLook, morph_look};
pub use necklace::NecklaceLook;
pub use part::PartLook;
pub use ranged::{AmmoLook, RangedLook};
pub use scroll::ScrollLook;
pub use sheath::SheathLook;
pub use shield::{ShieldLook, placed_shield_pieces};
pub use skin::Skin;
pub use stock::StockLook;
pub use tool::tool_pieces;
pub use under::UnderLook;
pub use vegetable::{VEGETABLE_VARIANTS, VegetableItemLook};

// Split into files (`cargo xtask lint` keeps files small).
mod batch;
mod blunt;
mod copy;
mod draw;
mod drawing;
mod edge;
mod fill;
mod hand;
mod held;
mod look;
mod look_of;
mod new_herbs;
mod paint;
mod parts;
mod pictures;
mod ranged;
mod samples;
mod scale;
mod scroll;
mod setting_look;
mod shape;
mod sheet;
mod shield;
mod spawn;
mod spell_scroll;
mod tune;
mod warm_up;

use batch::Batch;
use copy::{PageCopies, copy_pictures, extract_copies};
use draw::{draw_pictures, fill_pictures};
use drawing::{Part, StillCompiling, count_compiling};
use edge::EdgeMaterial;
pub use look::{Look, RingLook};
pub use look_of::look_of;
use paint::PaintMaterial;
pub use pictures::{ItemPicture, ItemPictures};
use scale::follow_interface_scale;
use shape::ShapeMaterial;
use spawn::{Paints, spawn_batch, spawn_cell};
use tune::Tune;

/// Render layers kept for this start here, past any the views use: three for
/// each page, the models, their shapes and their lines.
const FIRST_LAYER: usize = 16;
/// Pages that may be drawn at once.
const PAGES: usize = 4;
/// Width and height of a page of pictures, unless one needs more.
const PAGE_PIXELS: u32 = 1024;
/// A page's render layers, for its models, their shapes and their lines.
fn layers(slot: usize) -> [usize; 3] {
    [0, 1, 2].map(|layer| FIRST_LAYER + slot * 3 + layer)
}

/// Frames a page's cameras stay once nothing is compiling, to be sure of it being
/// drawn whole: something new to draw only starts compiling after a frame. Its
/// pictures are copied off in each of them but the last.
const FRAMES_ALIVE: u8 = 4;
/// How much of the world a picture shows, across: a model reaches about 1 each way.
const VIEW_WIDTH: f32 = 2.5;
/// Looking down at a slant, the way a thing lies on a table.
const CAMERA_AT: Vec3 = Vec3::new(0.0, 3.0, 1.0);
const CAMERA_UP: Vec3 = Vec3::NEG_Z;
/// How thick the black edge round every picture is, in its own pixels: pictures are
/// drawn at twice the size they are shown.
const OUTLINE_PIXELS: f32 = 4.0;
/// The most times over the pixels asked for a picture is drawn with, for a large
/// interface (see `ItemPictures::detail`).
const MOST_DETAIL: u32 = 2;
/// The screen's pixels to an interface pixel that pictures as asked for are sharp up
/// to: they are asked for at twice the size they are shown.
const SHARP_UP_TO: f32 = 2.0;

pub struct ItemArtPlugin;

impl Plugin for ItemArtPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<EdgeMaterial>::default())
            .add_plugins(MaterialPlugin::<PaintMaterial>::default())
            .add_plugins(MaterialPlugin::<ShapeMaterial>::default())
            .init_resource::<Tune>()
            .init_resource::<ItemPictures>()
            .init_resource::<CreatureModels>()
            .init_resource::<StillCompiling>()
            .init_resource::<PageCopies>()
            .init_resource::<warm_up::WarmUp>()
            .add_systems(Startup, warm_up::plan_warm_up)
            .add_systems(
                PostUpdate,
                model::drop_unused_models.run_if(on_real_timer(model::LOOK_EVERY)),
            )
            .add_systems(
                PostUpdate,
                (
                    follow_interface_scale,
                    new_herbs::follow_herbs,
                    warm_up::warm_up_next,
                    fill_pictures,
                    draw_pictures,
                )
                    .chain(),
            );
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        debug_api::add(app);
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        tune::add(app);
        #[cfg(all(feature = "debug-api", not(target_arch = "wasm32")))]
        save_picture::add(app);
        if let Some(render_app) = app.get_sub_app_mut(RenderApp) {
            render_app
                .add_systems(ExtractSchedule, (count_compiling, extract_copies))
                .add_systems(
                    Render,
                    copy_pictures
                        .after(RenderSystems::Render)
                        .before(RenderSystems::Cleanup),
                );
        }
    }
}

#[cfg(test)]
mod tests;
