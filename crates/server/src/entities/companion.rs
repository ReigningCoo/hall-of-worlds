//! Companions as mobs (companions plan PR 2): a pet, hireling or escortee a
//! character owns (`shared::companion`), standing on its owner's level and
//! taken along wherever they go by `crate::companions`. It fights on its
//! owner's side by its stance (`foes.rs`), keeps near them (`follow.rs`),
//! is a friend to them, their group and everyone's companions with them
//! (`feeling.rs`), and is knocked out at 0 Health, never killed
//! (`knocked.rs`). Never kept with a site. A wild animal tamed becomes one
//! where it stands (`tamed.rs`). A pet does the trick it was told
//! (`tricks.rs`, `sniff.rs`). A hireling's fights move its morale, which
//! feeds its courage (`morale.rs`). A hireling fights by its script and
//! toggles (`script.rs`). It keeps its own gear, which its owner gives to
//! a hireling through trade and takes back while it is knocked out
//! (`gear.rs`). A hireling's job decides its magic (`magic.rs`, `Mob::magic`).
//! It sneaks when it sees its owner sneak (`sneak.rs`). It eats and drinks
//! what its owner gives it (`fed.rs`).

mod fed;
mod feeling;
mod foes;
mod follow;
mod gear;
mod gear_trade;
mod grown;
mod kept;
mod knocked;
mod leash;
mod made;
mod magic;
mod morale;
mod panel;
mod rest;
mod script;
mod skills;
mod sneak;
mod sniff;
mod state;
mod tamed;
mod tricks;
mod work;

use shared::companion::{CompanionKind, CompanionLook, Job, Kit, Script, Stance, Toggles, Trick};
use shared::id::Id;
use shared::livestock::Stage;

use super::Mob;

pub(in crate::entities) use fed::{fed_restore, feeds};
pub(in crate::entities) use feeling::companion_wants;
pub(in crate::entities) use follow::mind_follow;
pub(crate) use gear::gear_kinds;
pub(crate) use grown::furthest;
pub(crate) use kept::Orders;
pub(crate) use made::{CompanionBody, companion_mob, spawn_as};
pub(crate) use magic::magic_of;
pub(crate) use magic::{book_roles, hireling_book};
pub(crate) use morale::{FightNote, MoraleEvent};
pub(super) use script::HOLD_COST;
pub(crate) use script::companion_kit;
pub(crate) use skills::hireling_sheet;
pub(crate) use sniff::Sniffed;
pub(crate) use state::CompanionState;
pub(crate) use tamed::Wild;
pub(crate) use tricks::{GUARD_REACH, Scouting, TrickState};
pub(crate) use work::{WorkSpot, work_stand};

/// What ties a mob to its owner (`Mob::companion`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Tie {
    /// The owner's entity id (their character's).
    pub(crate) owner: Id,
    /// Its owner's name, as everyone is told it ("Brindle, Ana's dog").
    pub(crate) owner_name: String,
    pub(crate) kind: CompanionKind,
    /// Its name, as everyone is told it.
    pub(crate) name: String,
    pub(crate) stance: Stance,
    /// Everyone on its side: its owner, their group mates and every
    /// companion of theirs on the level, itself too. Kept up each tick.
    pub(crate) side: Vec<Id>,
    /// Who its owner last went for (Assist goes for them too).
    pub(crate) assist: Option<Id>,
    /// Where it was told to stay (Stay), the cell it keeps to.
    pub(crate) stay: Option<(i64, i64)>,
    /// Knocked out (`knocked.rs`): lying where it fell, until it gets up.
    pub(crate) out: bool,
    /// Got up while a fight was still on: fear from being hurt counts double
    /// until it has seen no enemy for a while. The tick an enemy was last
    /// seen.
    pub(crate) shaken: Option<u64>,
    /// Never afraid (a fearless race's pet): getting up doesn't shake it.
    pub(crate) fearless: bool,
    /// Kept at The Way Inn (PR 5): staying by its bed or basket, seen only
    /// by its owner.
    pub(crate) kept: bool,
    /// The trick it was told to do (PR 9), and what it keeps meanwhile
    /// (`tricks.rs`).
    pub(crate) trick: Option<Trick>,
    pub(crate) tricks: TrickState,
    /// A hireling's morale, from its orders (PR 11): moving its courage.
    pub(crate) morale: Option<u8>,
    /// Its owner harmed someone in the last few seconds (from its orders).
    pub(crate) owner_fighting: bool,
    /// The fight it is in (`morale.rs`).
    pub(crate) fight: FightNote,
    /// What moved its morale, not yet taken (`take_morale_events`).
    pub(crate) events: Vec<MoraleEvent>,
    /// A hireling's kit (PR 12), from how it was made.
    pub(crate) kit: Kit,
    /// A hireling's job, from its save: the style its magic is rolled in.
    pub(crate) job: Option<Job>,
    /// The script it fights by (its owner's choice if its kit allows, else
    /// the one that suits it) and its toggles, from its orders.
    pub(crate) script: Script,
    pub(crate) toggles: Toggles,
    /// What it wears and carries (PR 13), kept with it rather than with a
    /// site, and whether it changed since its owner's save last took it
    /// (`gear.rs`).
    pub(crate) gear: Option<shared::item::Inventory>,
    pub(crate) gear_changed: bool,
    /// A hireling's skill sheet (companions' home plan PR 4), from its save,
    /// practised by its blows and casts (`skills.rs`), whether that changed
    /// since its owner's save last took it, and its practice windows (one
    /// practice per skill every 5 seconds, as a player's; never saved).
    pub(crate) skills: Option<shared::skill::Skills>,
    pub(crate) skills_changed: bool,
    pub(crate) practice: shared::skill::Windows<shared::skill::SkillId>,
    /// A hireling's spellbook (companions' home plan PR 5), from its save:
    /// what it casts from, by its sheet (`magic.rs`).
    pub(crate) spellbook: Option<shared::spell::Spellbook>,
    /// Sneaking with its owner (`sneak.rs`): never saved.
    pub(crate) sneaking: bool,
    /// Where it was sent to work for its owner (`work.rs`): never saved.
    pub(crate) work: Option<WorkSpot>,
    /// A pet's stage of life, from its orders (`grown.rs`); `None` until
    /// then, and for the rest.
    pub(crate) stage: Option<Stage>,
}

impl Tie {
    /// A companion (`kind`) of `owner` called `name`, standing with them.
    /// Its owner's name comes with its orders.
    pub(crate) fn new(owner: Id, kind: CompanionKind, name: String, stance: Stance) -> Self {
        Self {
            owner,
            owner_name: String::new(),
            kind,
            name,
            stance,
            side: vec![owner],
            assist: None,
            stay: None,
            out: false,
            shaken: None,
            fearless: false,
            kept: false,
            trick: None,
            tricks: TrickState::default(),
            morale: None,
            owner_fighting: false,
            fight: FightNote::default(),
            events: Vec::new(),
            kit: Kit::default(),
            job: None,
            script: Script::Guardian,
            toggles: Toggles::default(),
            gear: None,
            gear_changed: false,
            skills: None,
            skills_changed: false,
            spellbook: None,
            practice: Default::default(),
            sneaking: false,
            work: None,
            stage: None,
        }
    }

    /// Whether `id` is on its side.
    pub(crate) fn sides_with(&self, id: Id) -> bool {
        self.owner == id || self.side.contains(&id)
    }

    /// The spot it guards (Guard spot), if it does.
    pub(crate) fn guarding(&self) -> Option<(i64, i64)> {
        (self.trick == Some(Trick::GuardSpot))
            .then_some(self.stay)
            .flatten()
    }

    /// What everyone who sees it is told of it.
    pub(crate) fn look(&self) -> CompanionLook {
        CompanionLook {
            owner: self.owner,
            owner_name: self.owner_name.clone(),
            kind: self.kind,
            out: self.out,
        }
    }
}

impl Mob {
    /// What ties it to its owner, if it is a companion.
    pub(crate) fn companion(&self) -> Option<&Tie> {
        self.companion.as_ref()
    }

    /// Made a companion, in tests.
    #[cfg(test)]
    pub(crate) fn tie_to(&mut self, tie: Tie) {
        self.companion = Some(tie);
    }

    /// Its tie, to change while it is held off any level.
    pub(crate) fn companion_mut(&mut self) -> Option<&mut Tie> {
        self.companion.as_mut()
    }

    /// Whether it is a companion lying knocked out.
    pub(crate) fn knocked_out(&self) -> bool {
        self.companion.as_ref().is_some_and(|tie| tie.out)
    }

    /// Whether `id` is on its side, as a companion: its owner and theirs.
    pub(crate) fn sides_with(&self, id: Id) -> bool {
        self.companion
            .as_ref()
            .is_some_and(|tie| tie.sides_with(id))
    }
}

#[cfg(test)]
mod script_tests;
#[cfg(test)]
mod sneak_tests;
#[cfg(test)]
mod tests;
