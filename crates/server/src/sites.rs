//! Players in sites: entering, moving, stairs, leaving, sending each player their level's cells as
//! they come into sight. Sites keep generator versions, last visits and changes (`storage::SiteSave`).

use bevy::prelude::*;
use shared::dungeon::Sight;
use shared::protocol::SeenStairs;
use shared::site::SiteLevel;
use shared::spot::Spot;

use crate::storage::{CellMasks, SiteId};

// Split into files (`cargo xtask lint` keeps files small).
mod benches;
mod burning;
pub(crate) mod campfires;
mod cellar;
mod cells;
mod dev_area;
mod dev_furniture;
mod dev_place;
mod doors;
mod enter;
mod furnishings;
mod generator;
pub(crate) mod inn;
mod keepers;
mod key_place;
mod killed;
mod leave;
mod levels;
mod moves;
mod other_floors;
mod place;
mod place_name;
mod plants;
mod quest_dots;
mod quest_ground;
mod quest_place;
mod reach;
mod remembered;
pub(crate) mod saved_area;
mod shop_here;
mod sight;
mod spell_fires;
mod spell_marks;
mod trade;
pub(crate) mod traps;
mod trees;
mod up_down;
mod visit;
mod weather;
mod wild;

pub(crate) use benches::{BenchHere, fireside, settle_held, settle_storage, share_benches};
pub(crate) use benches::{BenchKey, HeldHere, bench_tools, create_bench, keep_bench, keep_held};
pub(crate) use benches::{lay_down_held, take_up_held};
use benches::{put_made_benches, stock_benches};
pub(crate) use burning::{Burning, burn_standing};
pub(crate) use campfires::{FireTarget, fire_target, light_or_feed, sync_campfires};
use cellar::{stock_cellar, stock_set_in_cellar};
use cells::{
    add_masks, all_cells, beside, cells_in, keep_within, level_chunks, nearby_cells, send_cells,
};
pub(super) use dev_area::generate_area;
pub(crate) use dev_furniture::{FurnitureChange, place_decor, place_furniture, share_furniture};
pub(crate) use dev_place::{dev_wilderness, land_near};
pub(crate) use doors::{
    DoorChange, Standing, door_act, door_to_kick, find_secret_doors, kick_door, learn_mates_door,
    learn_secret_doors, mob_opened, share_doors, unfound_secret_doors, unfound_secret_doors_near,
};
use doors::{DoorSite, VisitDoors, door_looks, ensure_locks, remember_doors, set_doors};
use enter::enter_site;
#[cfg(test)]
pub(crate) use enter::test_enter_poi;
pub(super) use enter::{dev_enter, enter_dungeon, enter_poi, generate, resume};
pub(crate) use generator::{seen_poi, site_generator};
pub(crate) use inn::{
    InnMove, InnState, Litter, Restocked, clear_litter, close_empty_inns, close_own_room,
    dev_to_inn, enter_from_hall, follow_inn, hidden_in_own_room, in_inn, in_own_room, inn_poi,
    keep_in_own_room, keep_own_room, leave_inn, move_inn, moved_in, out_of_inn, refuses_harm,
    restock_inns, wake_killed,
};
use keepers::{NewKeepers, keepers_in_window, keepers_of};
pub(crate) use keepers::{ShopTerms, keeper_building, near_shop, shop_terms, traded_with};
pub(crate) use key_place::key_place;
pub(super) use killed::killed;
use leave::leave_for_poi;
pub(super) use leave::{forget_site, leave, leave_dungeon, put_out, use_exit};
use levels::{NewVisit, arrive_again, enter_level, fall_through};
pub(super) use moves::{moved, refused, set_cell, teleport};
use other_floors::{OtherFloor, floors_of, see_other_floors};
pub(crate) use place::Mirror;
use place::{Arrival, Place, SetIn};
pub(crate) use place_name::place_name_of;
pub(crate) use plants::{
    PlantChange, PlantKey, keep_harvest, picked_by_another, picked_of, plant_key, put_plants,
    set_picked, share_plants, site_plants,
};
pub(crate) use quest_ground::QuestGround;
pub(crate) use quest_place::{QuestPlace, beside_giver, in_town, town_buildings};
pub(crate) use sight::update_sight;
pub(super) use sight::{forget_level, reveal_level, truesight_changed};
pub(crate) use spell_fires::{douse, light_by_spell};
pub(crate) use spell_marks::{SpellMarks, sync_spell_marks};
pub(super) use trade::open_trade;
pub(crate) use trees::{
    TreeChange, TreeNews, cell_of, grow_trees, keep_tree, saved_tree, share_trees, tree_here,
    tree_stage,
};
pub(super) use up_down::{go_down, go_up};
pub(crate) use weather::{LevelWeathers, dev_fog, tell_weather};
pub(super) use wild::{AreaGround, Sides, area_level, explore, follow, leave_by_key};
pub(crate) use wild::{found_on_map, wild_chunk};

/// How far in a town others can be made out, in cells.
const TOWN_SIGHT: u32 = 40;

/// A player's stay on a site level, or in the wilderness.
pub(crate) struct Visit {
    place: Place,
    id: SiteId,
    index: u32,
    level: SiteLevel,
    stairs: Vec<SeenStairs>, // as players see them
    /// Its doors, as they are now (also set on `level`).
    doors: VisitDoors,
    /// Where the player is, in units.
    position: Spot,
    /// The cells the client has been sent on this visit.
    sent: CellMasks,
    /// Those of them sent as remembered in the wilderness: the rest of `sent`
    /// only shape what is, or are near sight.
    known: CellMasks,
    /// The cells already looked out from for what to send, and what was seen
    /// from them, so each step only looks from the cells that are new.
    looked_from: Sight,
    loaded: Sight,
    /// What can be seen now, by the game's rule: who else is in sight. Worked out
    /// from `view_from`, and only again once the player has moved.
    view: Sight,
    view_from: Option<(i64, i64)>,
    /// The player has turned since what they see was worked out
    /// (`Client::look_round`).
    turned: bool,
    /// A quest dungeon level's stage door, worked out the first time it is
    /// asked for, as finding it floods the level once a door.
    stage: std::sync::OnceLock<Option<(i64, i64)>>,
    /// Its cells that are another map's too.
    mirrors: Vec<Mirror>,
    /// In the wilderness, which live area's mobs are about the player
    /// (`entities::WildAreas`); 0 until one is given.
    wild_area: u32,
    /// Cells Observation adds to sight's reach (`facing::Field::further`).
    further: u32,
    /// A building's other floors, seen from this one (`other_floors`).
    floors: Vec<OtherFloor>,
    /// Benches told of, by cell and whether each stands on furniture, and
    /// whether a hearth was told lit (`benches`).
    benches_sent: std::collections::BTreeMap<((i64, i64), bool), bool>,
    /// In The Way Inn, where what is in the player's own rooms is kept
    /// (`SiteId::InnRoom`): their copy of each, whoever else is in it.
    own_room: Option<SiteId>,
}

#[cfg(test)]
mod dev_area_tests;
#[cfg(test)]
mod difficulty_sight_tests;
#[cfg(test)]
mod leave_key_tests;
#[cfg(test)]
mod left_at_tests;
#[cfg(test)]
mod moves_tests;
#[cfg(test)]
mod other_floors_tests;
#[cfg(test)]
mod place_name_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod up_down_tests;
#[cfg(test)]
mod visit_for_tests;
