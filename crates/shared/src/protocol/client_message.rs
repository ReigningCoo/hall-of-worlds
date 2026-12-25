//! What a client sends the server.

use serde::{Deserialize, Serialize};

use super::login::{CharacterId, ComeBack, Credentials, LoginReceipt, NewCharacter};
use super::{
    DevAlignment, DevFurniture, DevGive, DevMobTool, DevSkills, DevVitals, DoorAsk, KindChange,
    OnlineSettings, PartMove, TradeAsk,
};
use crate::{ability::Ability, ability::BarChange, difficulty::Difficulties};
use crate::{creature::CreatureKind, dungeon::Cell, id::Id, item::Holder, item::Rotation};
use crate::{difficulty::Difficulty, movement::Step, poi::ChunkPos, poi::PoiKind};
use crate::{site::DevArea, spot::Spot, world::ClockRate};

/// From a client to the server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClientMessage {
    /// The first message on a connection: `LoginOptions` (the embedded server's own player: `Characters`).
    /// `makes_characters`: it can choose and make characters; `difficulty`: the player's default.
    Hello {
        protocol: u32,
        makes_characters: bool,
        difficulty: Difficulty,
    },
    /// Logs in, once `LoginOptions` has arrived, answered with `Characters`.
    Login(Credentials),
    /// Links Discord to the account logged in to (`DiscordLink`): answered with `OpenLogin`.
    LinkDiscord { back: ComeBack },
    /// Finishes the login (or link) this connection began, once the browser brings the receipt.
    FinishLogin(LoginReceipt),
    /// Plays this character of the account's, answered with `Welcome`.
    ChooseCharacter { id: CharacterId },
    /// Deletes one of the account's characters (save and all) while choosing: `Characters` again.
    DeleteCharacter { id: CharacterId },
    /// About roles: what the character is shown as, and the Accounts panel's.
    Role(super::RoleAsk),
    /// Makes a new character and plays them (`Welcome`), checking the name and the account's count.
    CreateCharacter(NewCharacter),
    /// Changes the difficulty (`Difficulty` either way): refused unless allowed, never Ironman's.
    SetDifficulty(Difficulty),
    /// The difficulties allowed (none: all), by the own player unless `HOW_DIFFICULTIES`; others move.
    SetDifficulties(Difficulties),
    /// Asks the server's clock now and then; `sent` (the client's time) comes back in `Pong`.
    Ping { sent: f64 },
    /// A step on the world map: checked, taken, then (once a tick) `Position`. `map` counts the
    /// maps since `Welcome` (one meant for the last is ignored); `number` the steps and moves.
    Step { map: u32, number: u32, step: Step },
    /// A move on a level or in the Hall, straight to `to` (`protocol::moves`).
    Move { map: u32, number: u32, to: Spot },
    /// Go into the poi in this chunk if near (`poi::can_enter_from`): its wilderness, at its entrance.
    EnterSite { chunk: ChunkPos },
    /// Use what is underfoot: stairs, or outside ground at the level's edge (to the world map); in
    /// the Hall, walking off its edge in front of a way into The Way Inn (`hall::inn_way_behind`).
    UseExit,
    /// Down the stairs underfoot; on the world map, explore the wilderness (`EnterLevel`; not in water).
    Down,
    /// Up the stairs underfoot if they go up; otherwise to the world map (`OnWorldMap`): the wilderness
    /// from outside ground, not into water; a site where `site::can_leave` allows; a Dev Area anywhere.
    Up,
    /// Stop or restart the world's clock (`Paused`); only with just this player on (`can_pause`).
    SetPaused(bool),
    /// Opens the server to others with these settings (`None` closes it): `Online`; own player only.
    SetOnline(Option<OnlineSettings>),
    /// Locks a networked server to accounts with Server Options, or opens it: `Lockdown` to them.
    SetLockdown(bool),
    /// Moves something carried to this place in this grid, turned this way: `Inventory`, moved or not.
    MoveItem {
        item: Id,
        to: Holder,
        x: u8,
        y: u8,
        rotation: Rotation,
    },
    /// Puts as much of a carried stack's top as fits on a carried look-alike: `Inventory`, done or not.
    StackItem { item: Id, onto: Id },
    /// Lays out a carried grid again, in one go (`Inventory::sort_grid`): what looks the same
    /// stacked, then largest first from the top left. `Inventory`; nothing changes if it won't fit.
    SortGrid { holder: Holder },
    /// Some items of a carried (mixed) stack lifted out together, in order: `then` is what to do
    /// with them, by the id of the lowest, answered as the message it stands for is.
    FromStack {
        stack: Id,
        items: Vec<Id>,
        then: PartMove,
    },
    /// The top `count` of a carried stack lifted out on its own, `then` done with it as for
    /// `FromStack`. A counted stack's (coins') part is new: the server gives it an id, put in
    /// `then` in place of the client's stand-in. Answered as `then` is.
    #[rustfmt::skip]
    PartOfStack { stack: Id, count: u32, then: PartMove },
    /// Throws something carried in the bin with all in it, destroying what was there: `Inventory`.
    BinItem { item: Id },
    /// Gives something carried to a mob near enough and in sight, which remembers it: `Inventory`.
    GiveItem { item: Id, to: Id },
    /// Opens a trade with someone: a shop's keeper (`Keepers`), within `trade::REACH` of its door,
    /// or a player or NPC within `trade::REACH`, after any steps to get there. Answered with
    /// `TradeStock` and `TradeNews::Opened` (a shop), `TradeNews::Between` or `Asking` (a
    /// character) if it can, else `Refused`; any trade open is closed.
    OpenTrade { with: Id },
    /// How the character takes trades with players, answered with `TradeNews::Setting`.
    SetTrading(crate::trade::TradingSetting),
    /// What these items are, to show in text (`item_text`): `ItemsLookedUp`, the first `MOST_LOOKED_UP`.
    LookUpItems(Vec<Id>),
    /// A change to the open trade, completing or closing it (`TradeAsk`).
    Trade(TradeAsk),
    /// Puts on something carried (a shield in a hand or slung, `at`), answered with `Inventory`, whether or not it went on. Taking it off is `MoveItem`.
    WearItem { item: Id, at: crate::wear::WearAt },
    /// Ties a carried, empty bag that can go on a belt to this bag slot (from 0): after the last bag if that
    /// slot is empty, or in place of the bag there, which goes in the own grid, empty (`Inventory::tie_bag`).
    /// Answered with `Inventory`, whether or not it could be done. Untying one is `MoveItem`.
    TieBag { item: Id, slot: u8 },
    /// Puts something carried or worn on the ground, in the nearest bag in the player's reach or a
    /// new one at their feet (`ground::nearest_in_reach`), in a site, after any moves to get there.
    /// Answered with `Inventory` and `GroundItems`, whether or not it could be done, as below.
    DropItem { item: Id },
    /// Puts as much of something in a bag in the player's reach as fits on a carried stack that looks the same, the rest staying on the ground.
    StackFromGround { item: Id, onto: Id },
    /// Takes something from a bag in the player's reach, to this place.
    TakeFromGround {
        item: Id,
        to: Holder,
        x: u8,
        y: u8,
        rotation: Rotation,
    },
    /// Puts on something from a bag in the player's reach, `at` as `WearItem`.
    WearFromGround { item: Id, at: crate::wear::WearAt },
    /// Throws away something from a bag in the player's reach, as `BinItem`.
    BinFromGround { item: Id },
    /// Locks or unlocks something carried or worn with its stack (`Item::locked`): `Inventory`.
    LockItem { item: Id, locked: bool },
    /// Eats the top one of something carried or in a bag in reach (`bonus::is_food`), in turn
    /// with steps (`Sheet::eat`). Answered with `Inventory` (`GroundItems`), `Sheet`, `Vitals`.
    Consume { item: Id },
    /// Pour a cask, vessel or bottle into another, carried or in reach (`shared::pour`): `Inventory`.
    Pour { from: Id, into: Id },
    /// Fill a carried lantern from a bottle of oil, as `Pour` (`shared::lantern::fill`): `Inventory`.
    FillLantern { lantern: Id, bottle: Id },
    /// Developer tools: new items of this kind for the character or `to`, made for this size
    /// (or the one getting them's own) and their fingers, answered with `Inventory`.
    DevGiveItem(DevGive),
    /// Developer tools: be told of every mob on the level, seen or not, or not.
    DevDetectMonsters(bool),
    /// Developer tools: truesight on or off: told what is secret about items and seeing secret doors,
    /// none found out. Answered with `Inventory`, and the level again if it has secret doors.
    DevTruesight(bool),
    /// Developer tools: god mode on or off: mobs ignore the character, who walks through them.
    DevGodMode(bool),
    /// Developer tools: this mob in sight dies for good, dropping what it had.
    DevKillMob { mob: Id },
    /// Developer tools: the character becomes this kind of creature, for good or only its
    /// body (`how`). What its new body can't wear drops. Answered with `Sheet` and `Inventory`.
    DevSetCreature { kind: CreatureKind, how: KindChange },
    /// Developer tools: the character is deleted for good, answered with `Characters`.
    DevDeleteCharacter,
    /// Developer tools: jump to this point on the map (`protocol::moves`), answered with `Teleported`.
    DevTeleport { x: i64, y: i64 },
    /// Developer tools: back to new characters' start on the world map (`OnWorldMap`); embedded only.
    DevBackToStart,
    /// Developer tools: to the Hall of Worlds, before the gate leading to World Gate `gate` (from 0;
    /// none: the nearest, or another world's first) of world `seed` (none: theirs). `EnterHall`.
    DevToHall { seed: Option<u64>, gate: Option<u8> },
    /// Developer tools: into The Way Inn from anywhere (`sites::dev_to_inn`: where its door leads).
    DevToInn,
    /// Developer tools: lightning near the player now, whatever the weather (a flash, a bolt near).
    DevLightning,
    /// Developer tools: Fog Here, thick fog on the player's level's outside cells, or gone again.
    DevFog,
    /// Developer tools: into a site of any kind and seed, any level, ruined 0 to 5; embedded only.
    DevEnterSite {
        kind: PoiKind,
        seed: u64,
        level: u32,
        ruin: u8,
    },
    /// Developer tools: change a cell of the player's level (not theirs); embedded servers only.
    DevSetCell { x: i64, y: i64, cell: Cell },
    /// Developer tools: move the world's time to this many game minutes since the world began, and/or
    /// have it run at another rate from now on, answered with `WorldClock` to everyone in that world.
    DevSetWorldClock {
        minutes: Option<f64>,
        rate: Option<ClockRate>,
    },
    /// Go through the World Gate `entrance` of this world (the player must be
    /// within `ENTER_REACH` of it, on the world map): into the Hall of Worlds,
    /// before the gate it leads to (`EnterHall`). Waits behind the steps there.
    EnterGate { entrance: u8 },
    /// Developer tools: to the world of this seed (any number; none: this one),
    /// at World Gate `gate` (from 0) if it has it, else where the player was,
    /// or a gate if new there; answered with `Welcome` (if new) and `OnWorldMap`.
    DevGoToWorld { seed: Option<u64>, gate: Option<u8> },
    /// Developer tools: show every poi, known or not (embedded server only).
    DevRevealPois,
    /// Developer tools: the character knows all of the level they are on, as if arriving again. Not in towns.
    DevRevealMap,
    /// Developer tools: the character forgets the level they are on (not in towns), answered as if
    /// arriving there anew; or on the world map, all of it (`ForgetWorldMap`, what is in sight).
    DevForgetMap,
    /// Developer tools: as `DevForgetMap`, and the server forgets it too: the site's save, or on
    /// the world map every site's, so they are made anew with their generators' current versions.
    /// Anyone else in a forgotten site is put out at its poi (`OnWorldMap`). Towns too.
    DevForgetMapOnServer,
    /// Developer tools: make a site of this kind, seed and ruin (0 to 5) as if new, not on the map, and go in.
    DevGenerateSite { kind: PoiKind, seed: u64, ruin: u8 },
    /// Developer tools: make a Dev Area as if new and go into it; its way out leads back.
    DevGenerateArea(DevArea),
    /// Developer tools: save, load or list Saved Areas (`SavedAreaAsk`), embedded server only.
    DevSavedArea(super::SavedAreaAsk),
    /// Developer tools for mobs (`DevMobTool`): make, inspect, delete, freeze.
    DevMobs(DevMobTool),
    /// Developer tools: harm, spend, fill or raise Health and Mana, answered with `Vitals`.
    DevVitals(DevVitals),
    /// Developer tools: the hidden alignment (`DevAlignment`), answered with `DevAlignment`.
    DevAlignment(DevAlignment),
    /// Developer tools: change the skills, or `who`'s in sight: `DevSkillsOf` and their `Sheet`.
    DevSkills { who: Option<Id>, change: DevSkills },
    /// Developer tools: furniture on the player's level for everyone there; not kept.
    DevFurniture(DevFurniture),
    /// Developer tools: traps on the player's level (`DevTraps`).
    DevTraps(super::DevTraps),
    /// Developer tools: dark gates and the character's endgame (`DevGates`).
    DevGates(super::DevGates),
    /// Developer tools: go to a debug report's place (Load in Debug Info).
    DevGoToPlace(super::DevGoToPlace),
    /// Change the action bar (`ability::BarChange`): answered with `ActionBar`, made or refused.
    ActionBar(BarChange),
    /// Use an ability on a creature, or on yourself with no `target`: `AbilityStarted`, or nothing.
    UseAbility {
        ability: Ability,
        target: Option<Id>,
    },
    /// Call off the ability winding up, if it hasn't landed: answered with `Landed::Cancelled`.
    CancelAbility,
    /// Take back an ability asked for still waiting to begin (moved, chose another); not answered.
    WithdrawAbility,
    /// Open or close doors (`DoorAsk`), in turn with the player's steps.
    Door(DoorAsk),
    /// The player turned in place to face this way (free and at once); not answered.
    Face(crate::facing::Heading),
    /// About quests (`QuestAsk`).
    Quest(super::QuestAsk),
    /// Harvest the herb patch or fruit plant at `(x, y)`: answered with `Pick`.
    Pick { x: i64, y: i64 },
    /// About corpses (`ButcherAsk`), in turn with the player's steps: answered with `Butcher`.
    Butcher(super::ButcherAsk),
    /// Developer tools: learn or forget herbs (`DevHerbs`), answered with `Sheet`.
    DevHerbs(super::DevHerbs),
    /// Runs an Alchemy process `count` times, as `UseAbility(Alchemy)` (`Landed::Alchemy`).
    Alchemy(crate::alchemy::AlchemyOrder),
    /// Set a cask fermenting: answered as `UseAbility(Ferment)` (`Landed::Fermented`).
    Ferment(crate::ferment::FermentOrder),
    /// About the character's personal map marks (`MarkAsk`).
    Mark(super::MarkAsk),
    /// Feed yeast or begin a starter (`YeastAsk`): answered with `Inventory`.
    Yeast(super::YeastAsk),
    /// About crafting benches (`BenchAsk`): tools on and off, or making one.
    Bench(super::BenchAsk),
    /// Runs a cooking process `count` times, as `UseAbility(Cook)` (`Landed::Cooked`).
    Cook(crate::cooking::CookOrder),
    /// About the recipe book (`RecipeAsk`): reading a scroll in, taking a recipe out.
    Recipe(super::RecipeAsk),
    /// Change the spellbook (`SpellbookAsk`): answered with `Sheet`, or `SpellbookRefused`.
    Spellbook(super::SpellbookAsk),
    /// A Teleport's move to a seen cell (`spell::may_teleport_to`), numbered as `Move`: `Position`.
    Teleport { map: u32, number: u32, to: Spot },
    /// Coat a carried weapon or ammunition with one carried paste (`shared::coating`): `Inventory`.
    Coat { paste: Id, target: Id },
    /// A note for new players (`ServerMessage::Tutorial`) has been read and closed.
    TutorialRead(super::Tutorial),
    /// Runs a woodworking order `count` times, as `UseAbility(Woodwork)` (`Landed::Woodwork`).
    Woodwork(crate::woodwork::WoodworkOrder),
    /// Runs a smithing order `count` times, as `UseAbility(Smith)` (`Landed::Smith`).
    Smith(crate::smithing::SmithingOrder),
    /// Runs a leatherwork order `count` times, as `UseAbility(Leatherwork)` (`Landed::Leatherwork`).
    Leatherwork(crate::leatherwork::LeatherworkOrder),
    /// Runs a tailoring order `count` times, as `UseAbility(Tailor)` (`Landed::Tailor`).
    Tailor(crate::tailoring::TailoringOrder),
    /// Runs a jewellery order `count` times, as `UseAbility(Jewellery)` (`Landed::Jewellery`).
    Jewellery(crate::jewellery::JewelleryOrder),
    /// Runs a glassblowing order `count` times, as `UseAbility(Glassblowing)` (`Landed::Glass`).
    Glassblow(crate::glassblowing::GlassblowingOrder),
    /// Runs a pottery order `count` times, as `UseAbility(Pottery)` (`Landed::Pottery`).
    Pottery(crate::pottery::PotteryOrder),
    /// Salt from a carried stack on carried meat or a raw hide (`shared::durability`): `Inventory`.
    Salt { salt: Id, target: Id },
    /// A line of chat (`crate::chat`): checked, then said, done or told, or a claim tried.
    Chat(crate::chat::ChatAsk),
    /// An ask about the player's group (`crate::group`), answered once every message is read.
    Group(crate::group::GroupAsk),
    /// An order to one of the player's companions (`crate::companion`), answered from its PR 2.
    Companion(crate::companion::CompanionAsk),
    /// About traps (`crate::trap::TrapAsk`): a safety worked, in turn with the player's steps.
    Trap(crate::trap::TrapAsk),
    /// Put out the fire faced (a campfire or fireplace): as an ability, `Landed::Extinguished`.
    Extinguish,
    /// Relight the dark World Gate the player is beside in the wilderness: `RelightNews`.
    Relight,
    /// Choosing on the player's own Astrolabe (`GateNews::Astrolabe`, `NoGate`, `Unmoved`).
    Astrolabe(crate::astrolabe::AstrolabeAsk),
}
