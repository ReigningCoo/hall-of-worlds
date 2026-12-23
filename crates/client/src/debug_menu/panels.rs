//! The moveable panels the menu opens: Drawing States, the world's time,
//! Teleport to World, Vitals, Give Item, Play Tune's Music panel and the rest.

use bevy::prelude::*;

mod armour;
mod arms;
mod beast_heads;
mod bottles;
mod clothes;
mod feet;
mod footwear;
mod fruit;
mod hair;
mod jewellery;
mod legs;
mod markings;
mod neck;
mod necklaces;
mod page;
mod sets;
mod smithing;
mod under;
mod vegetables;
mod waist;
mod woodwork;

// Split into files (`cargo xtask lint` keeps files small).
mod alignment;
mod bind;
mod change_creature;
mod create_bench;
mod create_bench_systems;
mod create_bench_where;
mod create_mob;
mod create_mob_systems;
mod dev_area;
mod dev_area_systems;
mod examine_mob;
mod furniture_order;
mod generate;
mod generate_form;
mod give;
mod give_form;
mod give_herb;
mod give_options;
mod give_preview;
mod give_systems;
mod give_target;
mod herbs;
mod html_sample;
mod kept_choices;
mod layout;
mod learn_skills;
mod learn_skills_rows;
mod learn_skills_systems;
mod music;
mod music_systems;
mod open;
mod other_floors;
mod pictures_form;
mod pictures_spawn;
mod pictures_systems;
mod place_furniture;
mod place_furniture_systems;
mod save_area;
mod save_area_systems;
mod saved_areas;
mod set_trap;
mod sound_cues;
mod steps;
mod teleport_to_world;
mod teleport_to_world_systems;
mod time_text;
mod vitals;
mod world_rate;
mod world_time;

pub(super) use crate::craft_panel::OptionValue;
use crate::craft_panel::{FIELDS, any, ui_name};
pub(super) use alignment::add_alignment_panel;
pub(super) use bind::bind_panels;
pub(super) use change_creature::{ChosenChange, press_creature_buttons, update_creature_buttons};
pub(super) use create_bench_systems::add_create_bench_panel;
pub(super) use create_mob::{
    MobChoice, MobClickToPlace, MobCreate, MobNewSeed, MobSeed, MobSwitch,
};
pub(super) use create_mob_systems::add_create_mob_panel;
pub(super) use dev_area::{
    DevAreaChoice, DevAreaCount, DevAreaCountStep, DevAreaForm, DevAreaGenerate, DevAreaNewSeed,
    DevAreaSeed,
};
pub(super) use dev_area_systems::add_dev_area_panel;
pub(super) use examine_mob::add_examine_mob_panel;
pub(super) use generate::{open_generate_panel, press_generate_buttons, update_generate_buttons};
use generate_form::new_seed;
pub(super) use generate_form::{
    GenerateButton, GenerateForm, GenerateKind, NewSeedButton, RuinButton, SeedBox,
};
use give_form::give_kinds;
pub(super) use give_form::{
    GiveButton, GiveChoice, GiveCount, GiveCountStep, GiveForm, GiveNoSpace, GiveOption,
    GivePreview, GiveRandomSeed, GiveSeed, SetChoice,
};
pub(super) use give_herb::{GiveHerb, choose_give_herb, fill_give_herb};
pub(super) use give_options::{choose_give_option, fill_give_options};
pub(super) use give_preview::show_give_preview;
pub(super) use give_systems::{
    choose_give_options, edit_give_boxes, press_give_button, start_give_panel,
};
pub(super) use give_target::{GiveTo, GiveToWords, follow_target};
pub(super) use herbs::add_herbs_panel;
pub(super) use html_sample::{fill_html_sample, show_html_events};
pub(super) use kept_choices::add_kept_choices;
use layout::show_if;
pub(super) use learn_skills_systems::add_learn_skills_panel;
pub(super) use music::add_music_panel;
pub(super) use open::{OpenPanels, forget_closed};
pub(super) use other_floors::add_other_floors_panel;
use pictures_form::{
    BLADE_PICTURE, HANDS_PICTURE, LARGE_PICTURE, LARGE_PICTURE_PIXELS, PICTURE, PICTURE_LABEL,
    PICTURE_PIXELS, PICTURE_ROW_LABEL, RING_COLUMNS, RING_ROWS, Shown, gem_to_show,
};
pub(super) use pictures_form::{
    GemPicture, LargePicture, PicturePages, PictureQualities, PicturesForm, PicturesGrid,
};
use pictures_spawn::{
    picture_label, spawn_blade_row, spawn_blunt_row, spawn_body_row, spawn_picture,
    spawn_picture_heading, spawn_picture_row, spawn_ring_row, spawn_shield_row,
};
pub(super) use pictures_systems::{choose_pictures, fill_pictures, show_pictures};
pub(super) use place_furniture::{FurnitureChoice, FurnitureClickToPlace, FurniturePlace};
pub(super) use place_furniture_systems::add_place_furniture_panel;
pub(super) use save_area_systems::add_save_area_panel;
pub(super) use set_trap::add_set_trap_panel;
pub(super) use sound_cues::add_sound_cues_panel;
pub(super) use steps::{press_panel_buttons, update_panel_buttons};
pub(super) use teleport_to_world::TeleportForm;
pub(super) use teleport_to_world_systems::{
    open_teleport_asked, press_teleport_buttons, update_teleport_buttons,
};
pub(super) use vitals::{press_vitals_buttons, update_vitals_buttons};
pub(super) use world_rate::{press_rate_buttons, update_rate_buttons};
pub(super) use world_time::{edit_time_box, press_time_steps};

/// Where the first panel goes, and how far along each one after it.
const FIRST_AT: Vec2 = Vec2::new(60.0, 110.0);
const NEXT_AT: Vec2 = Vec2::new(30.0, 30.0);

#[cfg(test)]
mod tests;
