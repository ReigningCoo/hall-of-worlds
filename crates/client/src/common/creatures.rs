//! Other creatures on the map, the Character panel's words, the player's speed, the
//! most they can carry, spent energy and making a character.

use bevy::prelude::*;

/// Another creature on the map: a mob or another player, as the server has told
/// this player of it.
#[derive(Component, Clone, Copy, Debug)]
pub struct Other {
    pub id: shared::id::Id,
    pub kind: shared::creature::CreatureKind,
    pub feeling: shared::sheet::Feeling,
    /// Another player's character, not a mob.
    pub player: bool,
    /// A player set never to trade (`EntityLook::never_trades`).
    pub never_trades: bool,
    /// How big it is: its kind's, or a size of its own (`EntityLook::size`:
    /// a split ooze's or slime's half), for its circle and reach.
    pub size: shared::creature::Size,
}

/// Another player seen sneaking (`EntityLook::sneaking`, then
/// `ServerMessage::Sneaking`), on their `Other`: shown crouching. The player's
/// own is `Sneaking`.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sneaks;

/// How high a mob seen flies (`EntityLook::flight`, then `ServerMessage::Flight`),
/// on its `Other`: drawn up off the ground and flapping (`animation`), out of reach
/// of blows while high (`shared::flight`). None for anyone who doesn't fly.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flies(pub shared::flight::Flight);

/// A mob seen asleep (`EntityLook::asleep`, then `ServerMessage::Asleep`), on
/// its `Other`: drawn curled up on the ground (`animation`'s `slumber`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asleep;

/// A mob seen holding someone in its coils (`EntityLook::gripping`, then
/// `ServerMessage::Gripping`), on its `Other`: a wyrm is drawn wound round them
/// (`animation`'s `wyrm`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gripping;

/// How old a mob seen is (`EntityLook::stage`), on its `Other`: a mute swan
/// raises its wings for its cygnets' sake (`animation`'s `busking`).
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtStage(pub shared::livestock::Stage);

/// Someone's companion seen (`EntityLook::companion`), on its `Other`: whose,
/// what kind, and whether knocked out. Named over its token, a dot of its own
/// colour on the maps.
#[derive(Component, Clone, Debug, PartialEq, Eq)]
pub struct Companioned {
    /// Its own name ("Brindle").
    pub name: String,
    pub companion: shared::companion::CompanionLook,
}

/// What a named mob does (`EntityLook::title`'s occupation): the inn's
/// staff and its innkeeper. Kept beside `Other` for those who have one.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Occupied(pub shared::mob::Occupation);

/// The Character panel's Abilities page, which `abilities` fills in.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct AbilitiesPage;

/// The Character panel's Spells page, which `abilities` fills in with the
/// spellbook.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SpellsPage;

/// The Character panel's Skills page, which `skills_page` fills in.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SkillsPage;

/// How much energy the player gains per tick (`shared::energy`), from what they are
/// and what they carry. The server keeps its own.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerSpeed(pub u32);

impl Default for PlayerSpeed {
    fn default() -> Self {
        Self(shared::energy::NORMAL_SPEED)
    }
}

/// What the player's moves on a level cost now, per mille
/// (`shared::sheet::Sheet::move_cost_per_mille`: more while Defend recharges
/// with a shield held), for pricing them as the server does
/// (`shared::energy::paced_move`).
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerMoveCost(pub u64);

impl Default for PlayerMoveCost {
    fn default() -> Self {
        Self(1000)
    }
}

/// How well the player climbs and runs (`shared::movement::Gait`), from their
/// skills, which `character` keeps up to date: world map steps cost by it, as
/// the server charges them.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerGait(pub shared::movement::Gait);

impl PlayerGait {
    /// The gait world map steps go at: the player's, or with someone escorted
    /// beside them, the slower's (owner), as the server charges them.
    pub fn on_world_map(self, escort: &EscortGait) -> shared::movement::Gait {
        match escort.0 {
            Some(theirs) => self.0.slower(theirs),
            None => self.0,
        }
    }
}

/// The gait of someone the player escorts who is with them
/// (`QuestNews::Escort`), which `quests` keeps: `None` when nobody is.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EscortGait(pub Option<shared::movement::Gait>);

/// How big the player is, by their kind (`shared::creature::Size`), which
/// `character` keeps up to date: their circle on levels and the ring round their feet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerSize(pub shared::creature::Size);

/// The most the player can carry, in grams, from what they are (`Sheet::capacity`),
/// which `character` keeps up to date.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CarryLimit(pub u32);

/// The player has done something that takes this much energy (`shared::energy`).
/// The server works out the same, and keeps its own.
#[derive(Message, Clone, Copy, Debug)]
pub struct SpentEnergy(pub u32);

/// Putting on or taking off took this much of the energy in `SpentEnergy`, which
/// `inventory` shows as a "Changing clothes" progress bar (`progress`) while it
/// is a second or more.
#[derive(Message, Clone, Copy, Debug)]
pub struct Dressing(pub u32);

/// Moving something in or out of a bag took this much of the energy in
/// `SpentEnergy` (durability plan PR 4: longer as worn bags wear), which
/// `inventory` shows as a progress bar while it is a second or more.
#[derive(Message, Clone, Copy, Debug)]
pub struct Rummaging(pub u32);

/// A hostile action involving the player: they were hit, they hit an enemy,
/// or an enemy turned on them or began an attack at them (`target` notices
/// these in what the server tells; `music` answers with combat music).
#[derive(Message, Clone, Copy, Debug, Default)]
pub struct Attacked;

/// What became of the player's work (an ability winding up), and anything else
/// whose time can be given back, unlike `SpentEnergy`'s (`energy::TimeOwed`).
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkEnergy {
    /// It began, taking this much energy.
    Begun(u32),
    /// It was called off before it was done: what is still owed for it comes
    /// back but for `penalty`. Said twice, it counts once.
    CalledOff { penalty: u32 },
    /// Not work: a spell's paralysis holds the player still this many ticks
    /// more, which may be given back (`LetGo`).
    Paralysed { ticks: u64 },
    /// It was dispelled or cut short with `before` ticks still to go, to end
    /// `sooner` ticks earlier: what was taken for them comes back.
    LetGo { before: u64, sooner: u64 },
    /// The player died: nothing is owed any more, for anything.
    Forgiven,
}

/// When the player can last be sure of having time for something (by `Time`,
/// in seconds): while they owe any, when that is over; since then, in the
/// past. `player` keeps it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct TimeFree(pub f64);

/// The server asked for a new character to be made (`ServerMessage::Characters`
/// with none to choose): `character_create` shows its screen until it is sent,
/// and the loading screen leaves it the input. `connection` sets it, and clears it
/// on hanging up.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MakingCharacter(pub bool);

/// Why the server turned down the character just sent
/// (`ServerMessage::CharacterRefused`): `character_create` opens again with
/// everything as it was and says why. `connection` sets it as it sets
/// `MakingCharacter` again, and clears it for a new character or on hanging up.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterRefused(pub Option<String>);

/// Whether a new character is made with `character_create`'s screen, which
/// `connection` tells the server in `Hello`. Off, the server makes a plain one
/// of the usual kind: `dev_tools` turns it off for runs that skip the menu
/// (`HOW_DEBUG_SKIP_CREATION`).
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct MakesCharacters(pub bool);

impl Default for MakesCharacters {
    fn default() -> Self {
        Self(true)
    }
}

/// How the player's body moves, kept from the start.
pub(super) fn register(app: &mut App) {
    app.init_resource::<PlayerSpeed>()
        .init_resource::<PlayerMoveCost>()
        .init_resource::<PlayerGait>()
        .init_resource::<EscortGait>()
        .init_resource::<PlayerSize>();
}
