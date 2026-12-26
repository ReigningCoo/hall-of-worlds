//! Making a mob from how it was rolled, and telling ones made by developer
//! tools from a level's own.

use shared::creature::Size;
use shared::id::Id;
use shared::item::Inventory;
use shared::mob::{Memory, Spawn};
use shared::poi::ChunkPos;
use shared::spot::Spot;

use super::regear::Geared;
use super::{Doing, Mob};
use crate::storage::SiteId;

/// Numbers from here on are mobs made by developer tools (Create Mob): no
/// level's own mob has one, and nothing about them is kept.
pub(super) const DEV_MOB_NUMBERS: u32 = 1 << 31;
/// A site's quest boss: kept like a level's own (`dead` while it is down).
pub(crate) const BOSS_NUMBER: u32 = DEV_MOB_NUMBERS - 1;
/// Someone a quester escorts (`escortee`), or a character's companion
/// (`companion`): never kept.
pub(super) const ESCORT_NUMBER: u32 = BOSS_NUMBER - 1;
/// Numbers from here up to the escortee's are extras a quest's "Slay" brings
/// (`quest_mobs`): never kept.
pub(super) const EXTRA_NUMBERS: u32 = 1 << 30;
/// Numbers from here up to the extras' are The Way Inn's folk
/// (`sites::inn::folk`): never kept.
pub(crate) const INN_NUMBERS: u32 = 1 << 29;
/// Numbers from here up to the inn's folk are halves split off oozes and
/// slimes (`split.rs`): never kept.
pub(super) const SPLIT_NUMBERS: u32 = 1 << 28;
/// Numbers from here up to the halves' are dark gates' guards (`guards`):
/// never kept here, as their gate keeps who has fallen.
pub(super) const GUARD_NUMBERS: u32 = 1 << 27;

impl Mob {
    /// A mob as rolled (`spawn`), carrying `carrying`, belonging on level
    /// `home_level`: at rest at home, remembering nothing.
    pub(super) fn new(id: Id, spawn: &Spawn, carrying: &Inventory, home_level: u32) -> Self {
        // Dressed, as players are; worked out again when its gear changes
        // (`Mob::regear`).
        let geared = Geared::of(spawn.kind, spawn.gender, &spawn.attributes, carrying);
        Mob {
            id,
            kind: spawn.kind,
            gender: spawn.gender,
            alignment: spawn.alignment,
            appearance: spawn.appearance.clone(),
            position: spawn.position,
            spot: Spot::middle_of(spawn.position),
            // Each its own way to begin with.
            heading: shared::facing::Heading(id.0.as_u128() as u16),
            home: spawn.position,
            doing: Doing::Idle,
            target: None,
            number: spawn.number,
            memory: Memory::default(),
            home_level,
            way_back: Vec::new(),
            energy: Default::default(),
            speed: geared.own_speed,
            own_speed: geared.own_speed,
            chilled: None,
            spells: Default::default(),
            shown: geared.shown,
            worn: geared.worn,
            scent: geared.scent,
            rolled: spawn.attributes,
            attributes: geared.attributes,
            bonuses: geared.bonuses,
            vitals: Default::default(),
            wielded: geared.wielded,
            fight: crate::combat::Fight {
                drink: super::DrinkMemory::carrying(carrying),
                ..Default::default()
            },
            harmed_by: Default::default(),
            pacing: Default::default(),
            still: false,
            kept_in: None,
            wild: false,
            escort: None,
            companion: None,
            guard: None,
            inn: None,
            title: None,
            void: spawn.void,
            boss: spawn.boss,
            seen_by: None,
            penned: spawn.penned,
            band: spawn.band,
            // The game's own until the server's are set (`run_mobs`).
            ways: super::Ways::of(shared::behaviour::Behaviours::built_in_ref().of(spawn.kind)),
            scores: Default::default(),
            wariness: Default::default(),
            think: Default::default(),
            foes: Default::default(),
            passed_over: None,
            archery: geared.archery,
            hive: spawn.hive,
            own_size: spawn.size,
            slumber: super::slumber::Slumber::of(spawn),
            wings: super::flight::Wings::of(
                spawn.kind,
                spawn.penned,
                Spot::middle_of(spawn.position),
            ),
        }
    }

    /// The most Health and Mana it can have, with its bonuses.
    pub(super) fn limits(&self) -> shared::vitals::Limits {
        let mut limits = (self.vitals).limits_with(&self.attributes, &self.bonuses, 0, None);
        if let Some(rank) = self.boss {
            limits.health = rank.most_health(limits.health);
        }
        // What a companion ate restores (companions' home plan PR 7).
        super::companion::fed_restore(&mut limits, self.spells.effects());
        limits
    }

    /// The site whose save keeps it, for a mob on a level of `here`: its own
    /// site's, if it is a site's mob about in the wilderness.
    pub(crate) fn kept_with(&self, here: SiteId) -> SiteId {
        self.kept_in.unwrap_or(here)
    }

    /// Puts its body at `spot`, and its thinking on the cell under it.
    pub(crate) fn place(&mut self, spot: Spot) {
        self.spot = spot;
        self.position = spot.cell();
    }

    /// Puts it at a cell's middle.
    pub(crate) fn put(&mut self, cell: (i64, i64)) {
        self.place(Spot::middle_of(cell));
    }

    /// How big it is, by its kind (and a hive member's caste: a queen is
    /// bigger, `Caste::size`), or its own (a split half): its circle on
    /// levels, its reach and what it carries.
    pub(crate) fn size(&self) -> Size {
        let race = self.kind.def().size;
        let kind = self.hive.map_or(race, |member| member.caste.size(race));
        self.own_size.unwrap_or(kind)
    }

    /// How it gets about on a level: its size, and what it stands on (a
    /// slime under closed doors too, a flyer over water and fences:
    /// `mob::kind_footing`; a penned flyer walks, kept in its pen).
    pub(crate) fn mover(&self) -> (Size, shared::clearance::Footing) {
        use shared::clearance::Footing;
        let footing = match shared::mob::kind_footing(self.kind) {
            Footing::Flies if self.penned => Footing::Walks,
            footing => footing,
        };
        (self.size(), footing)
    }

    /// A size of its own, if it has one (a split half), for others to be
    /// told (`EntityLook::size`).
    pub(crate) fn own_size(&self) -> Option<Size> {
        self.own_size
    }

    /// Whether developer tools made it: it is never kept.
    pub(super) fn is_dev_made(&self) -> bool {
        !self.wild && self.number >= DEV_MOB_NUMBERS
    }

    /// The poi whose site it belongs to, on a level of site `here`.
    pub(crate) fn home_chunk(&self, here: SiteId) -> Option<ChunkPos> {
        match self.kept_with(here) {
            SiteId::Poi(chunk) => Some(chunk),
            _ => None,
        }
    }

    /// Whether it is an extra a quest brought, which goes with the ground it
    /// was brought to.
    pub(super) fn is_extra(&self) -> bool {
        !self.wild && (EXTRA_NUMBERS..ESCORT_NUMBER).contains(&self.number)
    }

    /// Whether it is its site's quest boss.
    pub(crate) fn is_quest_boss(&self) -> bool {
        !self.wild && self.number == BOSS_NUMBER
    }

    /// Whether its site's save keeps it: a level's own or the boss, not one
    /// developer tools made, a quest's extra, a split-off half, a dark
    /// gate's guard or the inn's folk.
    pub(crate) fn is_kept(&self) -> bool {
        self.wild || self.number < GUARD_NUMBERS || self.is_quest_boss()
    }
}
