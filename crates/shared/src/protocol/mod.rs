//! Messages between the client and the server, and the `Link` that carries
//! them. See `docs/context/shared/protocol.md`.
//!
//! Clients send intents (`ClientMessage`); the server answers with what the
//! player may know (`ServerMessage`). Every message is encoded with postcard,
//! also in single player, where the link is an in-process channel.

mod address;
mod backlog;
mod characters;
mod level;
mod link;
mod login;
mod online;
mod version;

pub use address::{DEFAULT_PORT, FALLBACK_PORT, ServerAddress};
pub use backlog::Backlog;
pub use characters::{CharacterSummary, ListedCharacter};
pub use level::{
    ENTER_REACH, LEVEL_CHUNK_SIZE, LevelChunk, LevelInfo, LevelKind, RememberedLevel, SeenCampfire,
    SeenFelled, SeenFruit, SeenFungus, SeenHerb, SeenStairs, SeenTree, SeenVegetable, level_chunk,
};
pub use link::{
    ClientLink, Counted, Link, LinkError, ServerLink, Wire, counted, local_pair, wired,
};
pub use login::{
    APP_SCHEME, CharacterId, ComeBack, Credentials, DISCORD, DiscordLink, EmailAddress, GuestToken,
    LoginMethod, LoginReceipt, NewCharacter, SessionToken, receipt_key,
};
pub use online::{OnlineSettings, OnlineState, RouterPort};
pub use version::{GAME_NAME, ServerVersion, VERSION_PATH};

use crate::poi::CHUNK_SIZE;

// Split into files (`cargo xtask lint` keeps files small).
mod bench;
mod breath_news;
mod busy;
mod butcher;
mod cast_news;
mod client_message;
mod combat;
mod dev_alignment;
mod dev_furniture;
mod dev_gates;
mod dev_give;
mod dev_go_to_place;
mod dev_herbs;
mod dev_mob;
mod dev_skills;
mod dev_tool;
mod dev_traps;
mod dev_vitals;
mod door_ask;
mod gate_news;
mod inn_quest;
mod kind_change;
mod level_weather;
mod map_marks;
mod missile_news;
mod moves;
mod own_furniture;
mod part_move;
mod pick_news;
mod ping;
mod quest;
mod quest_marks;
mod quest_offer;
mod recipe_ask;
mod role_ask;
mod saved_area;
mod server_message;
mod shield_news;
mod shot_news;
mod spell_news;
mod spellbook_ask;
mod strike;
mod trade;
mod tutorial;
mod world_chunk;
mod yeast_ask;

pub use bench::{BenchAsk, BenchNews, DevBench, SeenBench};
pub use breath_news::BreathNews;
pub use busy::Busy;
pub use butcher::{ButcherAsk, ButcherNews, CorpseLook};
pub use cast_news::CastNews;
pub use client_message::ClientMessage;
pub use combat::{
    Alchemised, Cooked, Crafted, Jewelled, Landed, Leathered, Smithed, Tailored, Woodworked,
};
pub use dev_alignment::DevAlignment;
pub use dev_furniture::DevFurniture;
pub use dev_gates::DevGates;
pub use dev_give::DevGive;
pub use dev_go_to_place::{DevGoToPlace, PlaceAnswer, PlaceRefusal};
pub use dev_herbs::DevHerbs;
pub use dev_mob::{DevMob, DevMobTool};
pub use dev_skills::{DEV_SKILLS_LEARNT, DevSkills};
pub use dev_traps::{DevSafety, DevTraps};
pub use dev_vitals::{DEV_BONUS, DEV_BONUS_TICKS, DevVitals};
pub use door_ask::DoorAsk;
pub use gate_news::{BeyondNews, BrokenGate, ChosenGate, GateNews, RelightNews};
pub use inn_quest::{AnyQuest, InnAsk, InnEntry, InnNews, InnOffer, InnOfferState};
pub use kind_change::KindChange;
pub use level_weather::LevelWeather;
pub use map_marks::{MarkAsk, MarkNews};
pub use missile_news::{MissileId, MissileNews};
pub use moves::{MOST_MOVE, Stretch, cell_of_units, is_middle, units_of_cell};
pub use own_furniture::FurnitureAsk;
pub use part_move::PartMove;
pub use pick_news::PickNews;
pub use quest::{
    Ahead, BossMark, BossSign, DailyDone, DoneAhead, FindMark, Heard, Hint, LogEntry, Marker,
    Offer, OfferState, PlanetQuests, QuestAsk, QuestDots, QuestNews, QuestRefusal, QuestState,
};
pub use recipe_ask::{RecipeAsk, RecipeNews, RecipeRefused};
pub use role_ask::{FoundAccount, RoleAnswer, RoleAsk, RoleSource};
pub use saved_area::{SavedAreaAsk, SavedAreaNews};
pub use server_message::ServerMessage;
pub use shield_news::ShieldNews;
pub use shot_news::{ShotId, ShotNews};
pub use spell_news::SpellNews;
pub use spellbook_ask::SpellbookAsk;
pub use strike::Strike;
pub use trade::{Keeper, TradeAsk, TradeEnd, TradeNews};
pub use tutorial::Tutorial;
pub use world_chunk::{GateInfo, SeenPoi, WorldChunk, WorldInfo};
pub use yeast_ask::YeastAsk;

/// Bump whenever a message changes, so mismatched clients and servers refuse
/// each other instead of misreading messages.
pub const PROTOCOL_VERSION: u32 = 306;

/// The most items one `ClientMessage::LookUpItems` is answered for.
pub const MOST_LOOKED_UP: usize = 64;

/// Where a server's WebSocket is, beside the web client's files: what
/// network clients connect to.
pub const SOCKET_PATH: &str = "/ws";

/// How far from the player (east–west and north–south, in grid points) the
/// client may show anything on the world map: the corners of its window
/// turned 45°, plus a token.
pub const WORLD_MAP_SIGHT: i64 = 300;

/// How much further than `WORLD_MAP_SIGHT` the server sends world map
/// chunks, so the client already has them when they come into sight.
pub const WORLD_MAP_PRELOAD: i64 = CHUNK_SIZE;

#[cfg(test)]
mod tests;
