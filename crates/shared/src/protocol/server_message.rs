//! What the server sends a client.

use super::level::{LevelChunk, LevelInfo, RememberedLevel};
use super::login::{EmailAddress, LoginMethod, SessionToken};
use super::{Keeper, Landed, OnlineState, Strike, TradeNews, WorldChunk, WorldInfo};
use crate::ability::{Ability, ActionBar};
use crate::difficulty::{Difficulties, Difficulty};
use crate::item::{Inventory, Item, StackLimits};
use crate::role::{DebugTool, Powers, RoleBadge, ShownRole};
use crate::{ground::Load, id::Id, mob::EntityLook, vitals::VitalNow, world::WorldTime};
use serde::{Deserialize, Serialize};

/// From the server to a client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ServerMessage {
    /// The answer to `Hello`: the ways to log in here, and the address (`https://game.example.com`) providers send players back to, if any do, which a browser must have the game open from.
    LoginOptions {
        methods: Vec<LoginMethod>,
        address: Option<String>,
    },
    /// The account's characters, to choose from, delete or add to (if `can_create`), and the difficulties a new one may have: on logging in, and again after one is deleted.
    Characters {
        list: Vec<super::characters::ListedCharacter>,
        can_create: bool,
        difficulties: Difficulties,
    },
    /// The new character asked for wasn't made, and why: the client goes on choosing, nothing lost.
    CharacterRefused(String),
    /// The character's difficulty (`None` while there is no character yet) and the ones the server allows: after `Welcome`, after `SetDifficulty`, and whenever the server's change.
    Difficulty {
        current: Option<Difficulty>,
        allowed: Difficulties,
    },
    /// What someone the player is trading with has to trade.
    TradeStock { with: Id, items: Vec<Item> },
    /// A trade's news (`TradeNews`).
    Trade(TradeNews),
    /// The answer to `LookUpItems`: each item as the player may know it, alone (nothing in it or
    /// stacked on it), never where; `unknown`: ids it has nowhere it looks (destroyed, unloaded).
    ItemsLookedUp { found: Vec<Item>, unknown: Vec<Id> },
    /// What is in the bags on the ground within the player's reach (`ground::in_reach`), nearest bag
    /// first, on a change, only for them: where (in units) and all in them. Empty once none is.
    GroundItems {
        bags: Vec<crate::spot::Spot>,
        items: Vec<Item>,
    },
    /// A bag on the ground here (in units), looking this full: seen just now, or remembered
    /// on arriving on a level. Out of sight they aren't kept up to date until seen again.
    GroundSeen { at: crate::spot::Spot, load: Load },
    /// There is no bag here after all, as just seen.
    GroundGone { at: crate::spot::Spot },
    /// Who keeps each shop of a town (after `Buildings`), by `BuildingLook::id`; behind the door.
    Keepers(Vec<Keeper>),
    /// The player is in the game: the world they are in, its time (from the server's clock, which
    /// reads `server_clock` seconds now), and where on its world map they left off; `EnterLevel` follows in a site.
    Welcome {
        /// The character's name, as chosen in making them, and id (for `debug_report`).
        name: String,
        character: Option<super::CharacterId>,
        world: WorldInfo,
        time: WorldTime,
        server_clock: f64,
        x: i64,
        y: i64,
        /// The debug tools this client may use: by its role, everything but the Admin-only
        /// ones on a server with `HOW_DEBUG_TOOLS`, or all of them for a single player's own.
        debug_tools: std::collections::BTreeSet<DebugTool>,
        /// Whether this server pauses when asked: only single player's.
        can_pause: bool,
        /// How big stacks of items may get here.
        stacks: StackLimits,
        /// The account's role here, and what it may do: only for showing the
        /// right menus, as the server checks everything asked of it.
        role: RoleBadge,
        powers: Powers,
        /// The role the character is shown as to others, and what it may be.
        shown: ShownRole,
    },
    /// About roles (answering `ClientMessage::Role`, or a role changed in play).
    Role(super::RoleAnswer),
    /// The world map is forgotten; the chunks it may know follow (`DevForgetMap`).
    ForgetWorldMap,
    /// A new whole hour has begun (`% 24` the time of day); the tide follows it.
    Hour(u32),
    /// Lightning: `flash` where the player is (`WeatherField::lightning`, once a second), and a bolt
    /// near enough to see, if one strikes (never on a player or by a poi), the flash with the first.
    Lightning { flash: bool, strike: Option<Strike> },
    /// The weather on the player's level: on entering it, and when it changes (`LevelWeather`).
    Weather(super::LevelWeather),
    /// The world's time has been moved, or now runs at another rate.
    WorldClock(WorldTime),
    /// The server's clock stopped or started again at this many seconds, every world's with it.
    Paused { paused: bool, clock: f64 },
    /// The answer to `Ping`: its `sent`, and the server's clock (seconds), which worlds' time goes by.
    Pong { sent: f64, clock: f64 },
    /// The server won't talk to this client, and why.
    Refused(String),
    /// Something the player tried to put on didn't go on, and why (its `Inventory` follows).
    NotWorn {
        item: crate::id::Id,
        why: crate::wear::WearRefused,
    },
    /// Whether the server is open to other players, the answer to `SetOnline`.
    Online(OnlineState),
    /// The server is closing to others on purpose (Online turned off): don't try again. Its name.
    GoingOffline(String),
    /// Whether this networked server is locked down: told to accounts with Server Options after `Welcome` and whenever it changes, so their Online shows it (open while not). Never sent by an embedded server.
    Lockdown(bool),
    /// Every herb here, mods' too (`shared::herb`): straight after `Welcome`.
    Herbs(crate::herb::Herbs),
    /// A world map chunk, as this player knows it.
    WorldChunk(WorldChunk),
    /// A road between two towns, sent once it is worked out to anyone near enough to see any of it (towns are
    /// seen by all, so it gives nothing away). Sent once per connection; the client keeps it.
    Road(crate::road::Road),
    /// The player is now on this site level (or the wilderness); its cells follow.
    EnterLevel(LevelInfo),
    /// The wilderness's level is now this rectangle round the player: what
    /// the client has of it stays, and cells come as usual. Not a new map.
    WildernessWindow { bounds: (i64, i64, i64, i64) },
    /// In the wilderness, the kind of poi whose cutout the player now stands in (its site's first
    /// level set in, a cave mouth's hill, or the clearing round a way down), or none: sent after
    /// `EnterLevel` into the wilderness and whenever it changes. `name`: what it is called, if it
    /// has a name of its own (a town's, castle's or fort's).
    InPoi {
        kind: Option<crate::poi::PoiKind>,
        name: Option<String>,
    },
    /// Cells of the current level.
    LevelCells(LevelChunk),
    /// Cells of another level of this site the player knows: all on coming into the site (after `EnterLevel`), then more as they see them.
    RememberedLevel(RememberedLevel),
    /// A town's buildings, sent after `EnterLevel` and before its cells:
    /// players know a town's layout from the start.
    Buildings(Vec<crate::site::BuildingLook>),
    /// A farm's fields, sent after `EnterLevel` on its ground floor.
    Fields(Vec<crate::site::FieldLook>),
    /// A walled fort's walls, after `Fields` (always in the wilderness).
    Walls(Vec<crate::site::WallLook>),
    /// The player is now in the Hall of Worlds (`shared::hall`), at `at`. The client works out its
    /// cells itself. Positions in the Hall (this, and `Position`, `Teleported`, entities,
    /// `DevTeleport`) are counted from cell `origin`, where the Hall's `x` is billions, more than
    /// drawing can place: the Hall's own cell `x` is `at`'s cell's `x + origin`. `origin` is a
    /// multiple of `GATE_SPACING`, so the cells are the same either way.
    EnterHall { at: crate::spot::Spot, origin: i64 },
    /// The player is on the world map, here: back out of a site, or at the start by dev tools.
    OnWorldMap { x: i64, y: i64 },
    /// Developer tools: the player has jumped to here, on the map they are
    /// on, in its measure (`protocol::moves`).
    Teleported { x: i64, y: i64 },
    /// Where the server has the player on map `map` (see `ClientMessage::Step`), in its measure,
    /// once it has dealt with step or move `step`: the client adds what it did since, and moves the
    /// player there if it shows them elsewhere. Sent once a tick, when any arrived.
    Position { map: u32, step: u32, x: i64, y: i64 },
    /// All it carries, as the server has it: after Welcome and any ask to change it.
    Inventory(Inventory),
    /// What the character is like, for them alone: after `Welcome`, and when it changes.
    Sheet(crate::sheet::Sheet),
    /// A change to the spellbook refused (`SpellbookAsk`), and why: the book is as it was.
    SpellbookRefused(crate::spell::BookRefusal),
    /// The player's attributes with every bonus (`Sheet::attributes_with`), what
    /// rules go by: after `Sheet` on joining, and whenever they change.
    Attributes(crate::sheet::Attributes),
    /// Someone's Health and Mana now: `who` is `None` for the player's own (after
    /// `Sheet`, and whenever they change other than by refilling), or a group
    /// member's id. The client refills them itself (`VitalNow::after`).
    #[rustfmt::skip]
    Vitals { who: Option<Id>, health: VitalNow, mana: VitalNow },
    /// The World Gates the character has gone through, either way, as the Hall
    /// gates the pairs are (`hall::GatePlace::number`): after `Welcome`, and
    /// whenever another is added. Their water is drawn orange.
    VisitedGates(Vec<u32>),
    /// About dark gates near, and what the character has learnt of them (`GateNews`).
    Gates(super::GateNews),
    /// Something has come into sight: a mob or another player. The map changing
    /// (`EnterLevel`, `EnterHall`, `OnWorldMap`, `Teleported`) forgets everything seen before.
    EntitySeen(EntityLook),
    /// Everyone in sight whose way of moving changed this tick: one message a tick at most.
    Moves(Vec<super::Stretch>),
    /// Something has gone out of sight, or away; `died` (told only to those who saw it) if it died.
    EntityGone { id: Id, died: bool },
    /// The character's action bar: after `Sheet`, and answering every
    /// `ClientMessage::ActionBar`, so a refused change is put right.
    ActionBar(ActionBar),
    /// Someone in sight has begun an ability (`who` `None` for the player; `target`
    /// `None` at the player, `who` at themselves): it lands in `lands_in` action
    /// ticks and they can act again in `ready_in`.
    #[rustfmt::skip]
    AbilityStarted { who: Option<Id>, ability: Ability, target: Option<Id>, lands_in: u32, ready_in: u32 },
    /// What a craft's run just made for the player, as they may know it: before the run's `AbilityLanded`.
    Made(Box<Item>),
    /// What became of it (`who`, `target` as there; others' only if `Cancelled`).
    #[rustfmt::skip]
    AbilityLanded { who: Option<Id>, target: Option<Id>, landed: Landed },
    /// The player's spell is over: done, stopped or fizzled.
    CastEnded,
    /// A cast's gestures: whose (`None` the player's, else anyone's in sight) and the news.
    Cast(Option<Id>, super::CastNews),
    /// Busy at something for this many action ticks (0: stopped): whose (as `Cast`) and what.
    Busy(Option<Id>, super::Busy, u32),
    /// The player was killed: on the world map at full Health now. `permanent`
    /// on Ironman: the character is deleted, `Characters` following.
    Killed { permanent: bool },
    /// Someone in sight harmed by what the player neither did nor took (`AbilityLanded` tells those): how
    /// much, `left` per mille, `struck` where (spells, poison `None`), a critical, what kind of harm.
    #[rustfmt::skip]
    Harmed { id: Id, harm: crate::vitals::Points, left: u16, struck: Option<crate::combat::Struck>, critical: bool, kind: crate::combat::HarmKind },
    /// A tree in sight at `(x, y)` was chopped at: `done` per mille felled.
    TreeChopped { x: i64, y: i64, done: u16 },
    /// Developer tools: what the server knows of a mob, as lines (`DevMobTool::Inspect`).
    DevMobInfo { mob: Id, lines: Vec<String> },
    /// Developer tools: Saved Areas listed, saved or refused (`SavedAreaNews`).
    SavedArea(super::SavedAreaNews),
    /// Developer tools: the hidden alignment, after `ClientMessage::DevAlignment` alone.
    DevAlignment(crate::alignment::Alignment),
    /// Developer tools: the skills of the character (`who` none) or another, after `DevSkills`.
    #[rustfmt::skip]
    DevSkillsOf { who: Option<Id>, skills: crate::skill::Skills },
    /// The wilderness window's cells round known pois' cutouts (`Cutout::border`),
    /// sent with each window: hatched, a click walks there and leaves (`Up`).
    Borders(Vec<(i64, i64)>),
    /// Ground the wilderness keeps level (pois' covered cells, `Cutout::flats`: a rectangle each, its
    /// open cells not levelled), with a cutout's first cell sent in each window (`WildHeights::with_flats`).
    FlatGround(Vec<crate::movement::FlatGround>),
    /// The player has just found a poi in the wilderness, by seeing its way in or stepping inside it: known from now on (not sent for towns, known to all).
    PoiFound { kind: crate::poi::PoiKind },
    /// The answer to `Credentials::Provider` and `LinkDiscord`: the provider's page to log in on, in the browser, and the `state` its receipt will come with.
    OpenLogin { url: String, state: String },
    /// The login is finished: the token to log in with next time (`Credentials::Session`), and the address the provider gave, for the menus. `Characters` follows.
    LoggedIn {
        session: SessionToken,
        email: EmailAddress,
    },
    /// Logging in didn't work, and why: still logging in, it may try again or another way.
    LoginFailed(String),
    /// Whether the account logged in to has Discord linked, or can link it (`ClientMessage::LinkDiscord`).
    DiscordLink(super::DiscordLink),
    /// Whether someone is sneaking now (`Ability::Sneak`, a toggle): the player (`None`; `false` on joining) or another player seen (`EntityLook::sneaking`), after a change.
    Sneaking(Option<Id>, bool),
    /// How high a mob seen flies now (`crate::flight`, `EntityLook::flight`), after a change.
    Flight(Id, Option<crate::flight::Flight>),
    /// Whether a mob seen is asleep now (`EntityLook::asleep`), after a change.
    Asleep(Id, bool),
    /// Whether a mob seen holds someone in its coils now (`EntityLook::gripping`), after a change.
    Gripping(Id, bool),
    /// Whether a mob on the level is Alert to or Aware of the player (`shared::alertness`), on a change.
    MobAlert(bool),
    /// A door asked to open (`DoorAsk::Open`) stays shut, `locked` if locked without its key.
    DoorRefused { x: i64, y: i64, locked: bool },
    /// Everyone in sight who turned this tick without moving (a stretch in `Moves` turns them), one a tick.
    Turned(Vec<(Id, crate::facing::Heading)>),
    /// About quests (`QuestNews`).
    Quest(super::QuestNews),
    /// The action clock's tick now, after every `Sheet`: when effects end (`ACTION_TICKS_PER_SECOND`).
    Clock { tick: u64 },
    /// Developer tools: how a `DevGoToPlace` went (`PlaceAnswer`).
    DevPlace(super::PlaceAnswer),
    /// About harvesting a herb patch or fruit plant (`PickNews`).
    Pick(super::PickNews),
    /// About corpses on the player's level and butchering them (`ButcherNews`).
    Butcher(super::ButcherNews),
    /// An opened drink in a cask carried or in reach will soon be vinegar: the cask's name.
    VinegarSoon(String),
    /// About the character's personal map marks (`MarkNews`).
    Marks(super::MarkNews),
    /// About crafting benches on the player's level (`BenchNews`).
    Bench(super::BenchNews),
    /// About the recipe book (`ClientMessage::Recipe`): `RecipeNews`.
    Recipe(super::RecipeNews),
    /// A note for a new player, shown once when it is wanted (`Tutorial`).
    Tutorial(super::Tutorial),
    /// About missiles flying on the player's level (`MissileNews`).
    Missile(super::MissileNews),
    /// About shots and throws flying on the player's level (`ShotNews`).
    Shot(super::ShotNews),
    /// Spells happening on the player's level, to draw (`SpellNews`).
    Spell(super::SpellNews),
    /// Breath drawn and breathed out by someone in sight (`BreathNews`).
    Breath(super::BreathNews),
    /// Every mess mark on the player's floor of The Way Inn, whenever they change.
    InnMess(Vec<crate::inn::MessMark>),
    /// The player's shield being set on the ground or taken up (`ShieldNews`).
    Shield(super::ShieldNews),
    /// Whether the player is searching now (`Ability::Search`): after a change, `false` on joining.
    Searching(bool),
    /// A line of chat for the player (`crate::chat`): said, done, told, or the server's.
    Chat(crate::chat::ChatLine),
    /// News of the player's group or an invite to one (`crate::group`).
    Group(crate::group::GroupNews),
    /// News of the player's own companions (`crate::companion`).
    Companion(crate::companion::CompanionNews),
    /// The blood spots near the player on their level (`crate::blood`), when they change.
    Blood(Vec<crate::blood::BloodSpot>),
    /// Every trap and puzzle part the player knows on their level (`crate::trap::known`), when either changes.
    Traps(Vec<crate::trap::KnownTrap>, Vec<crate::trap::KnownPart>),
    /// Whether Detect Traps is on now (`Ability::DetectTraps`): as `Searching`.
    DetectingTraps(bool),
    /// A sound the player heard but couldn't see made (`crate::sound`): by its class, where, how loud.
    Sound(crate::sound::SoundNews),
}
