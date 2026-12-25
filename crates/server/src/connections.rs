//! Connected clients: reading their messages, answering them, saving their characters.

use bevy::prelude::*;
use shared::protocol::{CharacterId, ServerLink};
use shared::sheet::{Appearance, Build, Feeling, Sheet};
use shared::{creature::CreatureKind, energy::Energy, gender::Gender, id::Id, item::Inventory};
use shared::{poi::ChunkPos, wear::WornLook, world::WorldId};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::accounts::{AccountId, Accounts};
use crate::storage::CharacterWorldSave;
use crate::{ground::GroundTold, sites::Visit};

mod acted;
mod action;
mod action_bar;
pub(crate) mod alchemy;
pub(crate) mod alchemy_bench;
mod alcohol;
mod answer;
mod answer_dev;
mod answer_items;
mod bar_pour;
mod bash;
mod bench;
mod bonuses;
mod busy;
mod butcher;
mod campfire;
pub(crate) mod cast;
mod change_kind;
mod characters;
mod chat;
mod client;
mod collect_water;
mod combat;
mod connections_impl;
mod consume;
mod cook;
pub(crate) mod cook_run;
mod cut_kindling;
mod defend;
mod delete_character;
mod dev_alignment;
mod dev_audit;
mod dev_herbs;
mod dev_skills;
pub(crate) mod difficulty;
mod drink;
mod drink_vessel;
mod eat_dish;
pub(crate) mod eat_fruit;
mod eat_fungus;
mod eat_herb;
mod eat_vegetable;
mod facing;
mod feed_yeast;
mod fell_tree;
mod ferment;
mod fire_faced;
mod for_others;
pub(crate) mod fungus_harm;
pub(crate) mod gazed;
pub(crate) mod give;
mod give_items;
pub(crate) mod glass_pottery;
mod go_to_place;
pub(crate) mod group;
pub(crate) mod hands;
#[cfg(feature = "listen")]
mod hosting;
pub(crate) mod jewellery;
mod keys_found;
mod kick;
mod lantern;
mod learn_carried;
pub(crate) mod leatherwork;
mod leaving;
mod lightning;
pub(crate) mod lockdown;
mod login;
mod look_up;
mod map_marks;
mod messages;
mod moving;
mod new_character;
mod other_protocol;
mod phase;
mod pick_fruit;
mod pick_fungus;
mod pick_herb;
mod pick_vegetable;
mod playtime;
mod pour;
mod press_juice;
mod press_moromi;
mod press_oil;
mod recipe_book;
mod roads;
mod role;
mod role_ask;
mod rub_ointment;
mod scroll;
mod send_position;
mod send_sheet;
mod set_online;
pub(crate) mod smith;
mod spellbook;
pub(crate) mod stack_parts;
pub(crate) mod stand;
mod starting_kit;
mod strength_room;
mod stumble;
mod systems;
pub(crate) mod tailor;
pub(crate) mod tame;
mod trade;
mod visited_gates;
mod vitals;
mod waiting;
mod wearing;
mod welcome;
pub(crate) mod woodwork;

use action::Action;
pub(super) use answer::answer;
pub(crate) use combat::{MobShots, fly_mob_shots, loose_mob_shots, take_mob_blows, trapped};
pub(super) use keys_found::note_found as note_found_keys;
pub(super) use lightning::tell_of_lightning;
pub(crate) use login::{check_discord, tell_turned_down};
pub(crate) use messages::Sneak;
pub(super) use messages::handle_messages;
pub(crate) use moving::Arrival;
pub(crate) use phase::Phase;
pub use playtime::IDLE_MINUTES;
pub(super) use roads::send_roads;
#[cfg(feature = "debug-api")]
pub(super) use systems::save_all;
pub(super) use systems::{
    follow_quests, for_each_world, run_mobs, save_changes, save_due, share_doors, sync_entities,
    sync_ground, tell_the_time,
};
pub(crate) use trade::{hand_to_receive_box, trade_opened};
pub(super) use welcome::made_for;
use welcome::welcome;

/// The clients connected to this server, the accounts they log in to, items shown in chat, groups.
#[derive(Resource, Default)]
pub struct Connections {
    clients: Vec<Client>,
    accounts: Accounts,
    chat_items: chat::ChatItems,
    groups: group::Groups,
}

/// One connected client: its character, where it is and what it has been sent.
pub struct Client {
    pub(crate) link: ServerLink,
    /// The embedded server's own player (no login): its Owner, who may open it to others.
    pub(crate) host: bool,
    /// Its account's role, once logged in, and what it is shown as (`role.rs`).
    role: role::RoleState,
    #[cfg(feature = "listen")]
    /// What the host last asked of opening the server to others, not yet done.
    pub(crate) asked_online: Option<Option<shared::protocol::OnlineSettings>>,
    /// What it last asked of lockdown (`lockdown.rs`), not yet done.
    asked_lockdown: Option<bool>,
    pub(crate) phase: Phase,
    /// It said it can make a character (`Hello`), so a new one is made by it.
    makes_characters: bool,
    /// The account it logged in to (none on an embedded server).
    account: Option<AccountId>,
    /// How far it has got with logging in, and how long that may take.
    login: login::LoginUnderWay,
    /// Its account and the server's Discord, when membership is required.
    discord: login::DiscordGate,
    /// Its character: given when it connected, or decided by logging in.
    pub(crate) character_id: Option<CharacterId>,
    /// Its character's name, as others see it: set on joining.
    pub(crate) name: String,
    /// Whether it is to be disconnected (and was saved).
    gone: bool,
    /// The world its character is in, once joining has decided it (in the Hall, the last).
    pub(crate) world: Option<WorldId>,
    /// The world it has asked to go to (dev tools), moved to once this tick's messages are read.
    going_to: Option<(shared::world::WorldSeed, moving::Arrival)>,
    /// The place it has asked to go to (Load in Debug Info), gone to after any `going_to`.
    going_place: Option<shared::protocol::DevGoToPlace>,
    /// Its trading (`trade.rs`): any trade open, and its saved setting and receive box.
    trade: trade::Trading,
    /// Where they are with The Way Inn (`sites::InnState`).
    pub(crate) inn: crate::sites::InnState,
    /// What the character knows of this world, where in it, its pois and cells (`visit` on saving).
    pub(crate) character: CharacterWorldSave,
    /// What the character knows of other worlds, kept for saving.
    other_worlds: BTreeMap<WorldId, CharacterWorldSave>,
    pub(crate) inventory: Inventory, // what the character carries
    /// Dev tools: told of every mob on its level; ignored by mobs and walking through them; told items' secrets.
    pub(crate) detect_monsters: bool,
    pub(crate) god_mode: bool,
    pub(crate) truesight: bool,
    /// The way the character faces (`facing.rs`): not saved.
    pub(crate) heading: shared::facing::Heading,
    /// Who the client has been told is in sight, and where.
    pub(crate) seen_entities: BTreeMap<Id, (i64, i64)>,
    /// The way each was last told facing (`EntityLook::heading`, `Turned`), and feeling; its level's weather (`sites::tell_weather`).
    pub(crate) seen_headings: BTreeMap<Id, shared::facing::Heading>,
    pub(crate) seen_feelings: BTreeMap<Id, Feeling>,
    pub(crate) told_weather: Option<shared::protocol::LevelWeather>,
    /// What each could be seen wearing when last told, to tell again on a change.
    pub(crate) seen_worn: BTreeMap<Id, Vec<WornLook>>,
    /// The marks each was told with, to tell again on a change.
    pub(crate) seen_marks: BTreeMap<Id, Option<shared::role::RoleBadge>>,
    /// Stage of life, own size, name and companion look, as last told.
    pub(crate) seen_stages: BTreeMap<Id, crate::entities::Redrawn>,
    /// Each one's light, never trading, sneaking and flight when told (`EntityLook::light`, `never_trades`, `sneaking`, `flight`).
    pub(crate) seen_lights: BTreeMap<Id, (u32, bool, bool, Option<shared::flight::Flight>)>,
    /// What the character is like.
    pub(crate) sheet: Sheet,
    /// Its action bar and the World Gates it has gone through (`CharacterSave::action_bar`, `gates`).
    action_bar: shared::ability::ActionBar,
    gates: BTreeSet<u32>,
    /// What it was last told is on the ground under the player.
    pub(crate) ground_told: GroundTold,
    /// Its character's playtime, and when its player last did anything.
    pub(crate) activity: playtime::Activity,
    /// Health and Mana's most as the client was last told; what its bonuses go by (`bonuses.rs`).
    vitals_told: Option<shared::vitals::Limits>,
    bonused: bonuses::Bonused,
    /// How much it can do now, and how fast that comes back.
    energy: Energy,
    pub(crate) speed: u32,
    /// What it asked to do and hasn't the energy for yet, in order; the ability winding up and attacks.
    waiting: VecDeque<Action>,
    /// The tick its queue was served up to while actions waited; `None` once empty (`messages/act.rs`).
    served_at: Option<u64>,
    fight: crate::combat::Fight,
    /// What Press Oil or Press Juice (a fruit) presses while it goes on.
    pressing: Option<shared::potion::Pressing>,
    /// The crafts' processes and orders run, with runs left; what Ferment sets going (`ferment.rs`).
    alchemy: Option<shared::alchemy::AlchemyOrder>,
    cooking: Option<shared::cooking::CookOrder>,
    woodwork: Option<shared::woodwork::WoodworkOrder>,
    smithing: Option<shared::smithing::SmithingOrder>,
    leatherwork: Option<shared::leatherwork::LeatherworkOrder>,
    tailoring: Option<shared::tailoring::TailoringOrder>,
    jewellery: Option<shared::jewellery::JewelleryOrder>,
    glass_pottery: glass_pottery::Orders,
    fermenting: Option<shared::ferment::FermentOrder>,
    /// The spell asked for, and the one under way (`cast.rs`); shots in flight (`combat/shoot.rs`).
    casting: cast::Casting,
    shooting: combat::Shooting,
    /// Its open practice windows, by skill and by kind of foe.
    learning: crate::combat::Learning,
    /// What a character being made here asked to be, for when they first join.
    starting_as: Option<(CreatureKind, Gender, Appearance, Build)>,
    /// Its character's difficulty: from `Hello`, making them or their save.
    pub(crate) difficulty: Option<shared::difficulty::Difficulty>,
    /// Killed on Ironman: deleted once the mobs' turn is done (`systems`).
    pub(crate) died_for_good: bool,
    /// What the host last asked the server to allow, not yet done.
    asked_difficulties: Option<shared::difficulty::Difficulties>,
    /// Whether `character` (or the visit) changed since it was saved.
    pub(crate) unsaved: bool,
    /// The site level the player is on, if any.
    pub(crate) visit: Option<Visit>,
    /// In the Hall of Worlds, where the client's `x` counts from (`EnterHall`).
    pub(crate) hall_origin: i64,
    /// The world map chunks it has been sent on this connection.
    pub(crate) world_chunks: BTreeSet<ChunkPos>,
    /// The roads it has been sent on this connection.
    pub(crate) sent_roads: BTreeSet<shared::road::RoadLink>,
    /// Every poi shown, known or not: where all are known (`ServerOptions::all_pois_known`), or by dev tools.
    pub(crate) reveal_pois: bool,
    /// Maps the player has been put on since `Welcome` (`Step`); the last step dealt with this tick.
    pub(crate) map: u32,
    last_step: Option<u32>,
    /// The last step dealt with on this map, for Air's `Position` (0: none).
    steps_done: u32,
    /// Items it has asked after (`LookUpItems`), answered once this tick's messages are read.
    looking_up: Vec<Id>,
    /// Its chat: how fast it talks, and its lines waiting to be delivered (`chat.rs`).
    chat: chat::Chat,
    /// Its group asks waiting, and whether its Health and Mana were sent this tick (`group.rs`).
    group: group::GroupState,
    /// Dev tools for other players (Give Item, Learn Skills), once messages are read.
    for_others: Vec<(Id, for_others::ForOther)>,
    /// Abilities begun or called off this tick, for everyone who sees them (`entities::sync`).
    pub(crate) acted: Vec<crate::entities::Acted>,
    /// Casts' gestures this tick, for everyone who sees them (`entities::sync`).
    pub(crate) cast_news: Vec<shared::protocol::CastNews>,
    /// What they were busy at this tick, for everyone who sees them.
    pub(crate) busy: Vec<(shared::protocol::Busy, u32)>,
    /// Where and in which world it was last looked at for quests.
    pub(crate) quest_seen: crate::quests::Seen,
    /// Its character's companions (`crate::companions`), and its endgame (`crate::dark_gates`).
    pub(crate) companions: crate::companions::Companions,
    pub(crate) endgame: crate::dark_gates::Endgame,
}

#[cfg(test)]
mod action_bar_tests;
#[cfg(test)]
mod away_tests;
#[cfg(test)]
mod bag_slot_tests;
#[cfg(test)]
mod bonuses_tests;
#[cfg(test)]
mod dev_audit_tests;
#[cfg(test)]
mod dev_skills_tests;
#[cfg(test)]
mod difficulty_tests;
#[cfg(test)]
mod discord_login_tests;
#[cfg(test)]
mod fruit_tests;
#[cfg(test)]
mod fungus_tests;
#[cfg(test)]
mod go_to_place_tests;
#[cfg(test)]
mod herb_tests;
#[cfg(test)]
mod idle_tests;
#[cfg(test)]
mod joining_tests;
#[cfg(test)]
mod lockdown_tests;
#[cfg(test)]
mod login_tests;
#[cfg(test)]
mod look_up_tests;
#[cfg(test)]
mod map_marks_tests;
#[cfg(test)]
mod new_character_tests;
#[cfg(test)]
mod pois_known_tests;
#[cfg(test)]
mod recipe_book_tests;
#[cfg(test)]
mod role_ask_tests;
#[cfg(test)]
mod shapeshift_tests;
#[cfg(test)]
mod spellbook_tests;
#[cfg(test)]
mod strength_room_tests;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod vegetable_tests;
#[cfg(test)]
mod vitals_tests;
#[cfg(test)]
mod wearing_tests;
#[cfg(test)]
mod worlds_tests;
