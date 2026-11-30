//! Connected clients: reading their messages, answering them, saving their characters.

use bevy::prelude::*;
use shared::creature::CreatureKind;
use shared::energy::Energy;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::Inventory;
use shared::poi::ChunkPos;
use shared::protocol::{CharacterId, ServerLink};
use shared::sheet::{Appearance, Build, Feeling, Sheet};
use shared::wear::WornLook;
use shared::world::WorldId;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::accounts::{AccountId, Accounts};
use crate::ground::GroundTold;
use crate::sites::Visit;
use crate::storage::CharacterWorldSave;

mod action;
mod action_bar;
mod alchemy;
mod alchemy_bench;
mod alcohol;
mod answer;
mod answer_dev;
mod answer_items;
mod bar_pour;
mod bench;
mod bonuses;
mod butcher;
mod campfire;
mod cast;
mod change_kind;
mod characters;
mod client;
mod collect_water;
mod combat;
mod connections_impl;
mod consume;
mod cook;
mod cook_kitchen;
mod cook_use;
mod cut_kindling;
mod delete_character;
mod dev_alignment;
mod dev_audit;
mod dev_herbs;
mod dev_skills;
pub(crate) mod difficulty;
mod drink;
mod drink_vessel;
mod eat_dish;
mod eat_fruit;
mod eat_fungus;
mod eat_herb;
mod eat_vegetable;
mod facing;
mod feed_yeast;
mod fell_tree;
mod ferment;
mod for_others;
mod fungus_harm;
mod give;
mod give_items;
mod go_to_place;
mod keys_found;
mod kick;
mod lantern;
mod lightning;
pub(crate) mod lockdown;
mod login;
mod look_up;
mod map_marks;
mod messages;
mod moving;
mod new_character;
mod other_protocol;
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
mod send_sheet;
mod spellbook;
mod stack_parts;
mod starting_kit;
mod strength_room;
mod stumble;
mod systems;
mod trade;
mod visited_gates;
mod vitals;
mod wearing;
mod welcome;

use action::Action;
pub(super) use answer::answer;
pub(crate) use combat::{MobShots, fly_mob_shots, loose_mob_shots, take_mob_blows};
pub(super) use keys_found::note_found as note_found_keys;
pub(super) use lightning::tell_of_lightning;
pub(crate) use login::check_discord;
pub(super) use login::finish_logins;
pub(crate) use messages::Sneak;
pub(super) use messages::handle_messages;
pub(crate) use moving::Arrival;
pub use playtime::IDLE_MINUTES;
pub(super) use roads::send_roads;
#[cfg(feature = "debug-api")]
pub(super) use systems::save_all;
pub(super) use systems::{
    follow_quests, run_mobs, save_changes, share_doors, sync_entities, sync_ground, tell_the_time,
};
pub(crate) use trade::trade_opened;
pub(super) use welcome::made_for;
use welcome::welcome;

/// The clients connected to this server, and the accounts they log in to.
#[derive(Resource, Default)]
pub struct Connections {
    clients: Vec<Client>,
    accounts: Accounts,
}

impl Connections {
    /// Players in the game now, and characters on the server in all.
    pub(crate) fn player_counts(&self) -> (usize, usize) {
        let online = self.clients.iter();
        let online = online.filter(|client| client.phase == Phase::Playing);
        (online.count(), self.accounts.names_taken())
    }
}

/// What a client is told when saves can't be reached. Nothing has been lost.
const SAVES_TROUBLE: &str = "the server can't reach its saves just now: try again soon";

/// The most things a client can be waiting to do: a second or so of the quickest steps.
/// More are going faster than it can: dropped, and put right by `Position`.
const MOST_WAITING: usize = 64;

/// How far a client has got, from connecting to playing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Nothing heard yet: `Hello` comes first.
    Greeting,
    /// Told how to log in; `Login` comes next.
    LoggingIn,
    /// Logged in and told its characters; choosing or making one.
    Choosing,
    /// Its character is decided, and `handle_messages` will welcome it.
    Joining,
    /// Welcomed, with its character loaded.
    Playing,
}

/// One connected client: its character, where it is and what it has been sent.
pub struct Client {
    pub(crate) link: ServerLink,
    /// The embedded server's own player (no login): its Owner, who may open it to others.
    pub(crate) host: bool,
    /// Its account's role, once logged in, and what it is shown as (`role.rs`).
    role: role::RoleState,
    /// What the host last asked of opening the server to others, not yet done.
    pub(crate) asked_online: Option<Option<shared::protocol::OnlineSettings>>,
    /// What it last asked of lockdown (`lockdown.rs`), not yet done.
    asked_lockdown: Option<bool>,
    pub(crate) phase: Phase,
    /// It said it can make a character (`Hello`), so a new one is made by it.
    makes_characters: bool,
    /// The account it logged in to (none on an embedded server).
    account: Option<AccountId>,
    /// The login it began on a provider's website, by its state (`oidc`).
    login_state: Option<String>,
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
    /// The world it has asked to go to (dev tools), moved to once its
    /// messages this tick have been read.
    going_to: Option<(shared::world::WorldSeed, moving::Arrival)>,
    /// The place it has asked to go to (Load in Debug Info), gone to after any `going_to`.
    going_place: Option<shared::protocol::DevGoToPlace>,
    /// Its trading (`trade.rs`): any trade open, and its saved setting and receive box.
    trade: trade::Trading,
    /// Where they are with The Way Inn (`sites::InnState`).
    pub(crate) inn: crate::sites::InnState,
    /// What the character knows of this world and where they are in it: the
    /// pois and cells they know (`visit` is filled in on saving).
    pub(crate) character: CharacterWorldSave,
    /// What the character knows of other worlds, kept for saving.
    other_worlds: BTreeMap<WorldId, CharacterWorldSave>,
    /// What the character carries.
    pub(crate) inventory: Inventory,
    /// Dev tools: it is told of every mob on its level, seen or not.
    pub(crate) detect_monsters: bool,
    /// Dev tools: mobs take no notice of it, and it can walk through them.
    pub(crate) god_mode: bool,
    /// Dev tools: it is told items' secrets, without them being found out.
    pub(crate) truesight: bool,
    /// The way the character faces (`facing.rs`): not saved.
    pub(crate) heading: shared::facing::Heading,
    /// Who the client has been told is in sight, and where.
    pub(crate) seen_entities: BTreeMap<Id, (i64, i64)>,
    /// The way each was last told facing (`EntityLook::heading`, `Turned`).
    pub(crate) seen_headings: BTreeMap<Id, shared::facing::Heading>,
    /// How the client has been told they feel.
    pub(crate) seen_feelings: BTreeMap<Id, Feeling>,
    /// What each could be seen wearing when last told, to tell again on a change.
    pub(crate) seen_worn: BTreeMap<Id, Vec<WornLook>>,
    /// The marks each was told with, to tell again on a change.
    pub(crate) seen_marks: BTreeMap<Id, Option<shared::role::RoleBadge>>,
    /// The stage of life each was told at, to tell again as it grows.
    pub(crate) seen_stages: BTreeMap<Id, shared::livestock::Stage>,
    /// Each one's light and never trading when told (`EntityLook::light`, `never_trades`).
    pub(crate) seen_lights: BTreeMap<Id, (u32, bool)>,
    /// What the character is like.
    pub(crate) sheet: Sheet,
    /// Its action bar (`CharacterSave::action_bar`).
    action_bar: shared::ability::ActionBar,
    /// The World Gates it has gone through (`CharacterSave::gates`).
    gates: BTreeSet<u32>,
    /// What it was last told is on the ground under the player.
    pub(crate) ground_told: GroundTold,
    /// Its character's playtime, and when its player last did anything.
    pub(crate) activity: playtime::Activity,
    /// How much Health and Mana there can be, as the client was last told.
    vitals_told: Option<shared::vitals::Limits>,
    /// What its bonuses go by (`bonuses.rs`).
    bonused: bonuses::Bonused,
    /// How much it can do now, and how fast that comes back.
    energy: Energy,
    pub(crate) speed: u32,
    /// What it has asked to do and hasn't had the energy for yet, in order.
    waiting: VecDeque<Action>,
    /// The ability it is winding up, and its attacks so far.
    fight: crate::combat::Fight,
    /// What Press Oil or Press Juice (a fruit) presses while it goes on.
    pressing: Option<shared::potion::Pressing>,
    /// The Alchemy process being run and the runs left (`alchemy.rs`).
    alchemy: Option<shared::alchemy::AlchemyOrder>,
    /// The cooking process being run and the runs left (`cook.rs`).
    cooking: Option<shared::cooking::CookOrder>,
    /// What Ferment sets going while it winds up (`ferment.rs`).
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
    /// Every poi shown, known or not: while `ALL_POIS_KNOWN`, or by dev tools.
    pub(crate) reveal_pois: bool,
    /// How many maps the player has been put on since `Welcome` (`Step`).
    map: u32,
    /// The last step dealt with this tick, to send `Position` for.
    last_step: Option<u32>,
    /// The last step dealt with on this map, for Air's `Position` (0: none).
    steps_done: u32,
    /// Items it has asked after (`LookUpItems`), answered once every client's
    /// messages this tick have been read.
    looking_up: Vec<Id>,
    /// Dev tools for other players (Give Item, Learn Skills), once messages are read.
    for_others: Vec<(Id, for_others::ForOther)>,
    /// Where and in which world it was last looked at for quests.
    pub(crate) quest_seen: crate::quests::Seen,
}

#[cfg(test)]
mod action_bar_tests;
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
