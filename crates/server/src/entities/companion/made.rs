//! Making a companion's mob from how it was rolled: its kind, gender and
//! seed, the same body each time it is made.

use shared::behaviour::Band;
use shared::creature::CreatureKind;
use shared::gender::Gender;
use shared::id::Id;
use shared::mob::{Memory, Spawn, spawn_at};
use shared::rng::Seed;

use super::super::made::ESCORT_NUMBER;
use super::super::{Mob, dressed};
use super::Tie;
use crate::ServerWorld;

/// How a companion's body is rolled: its kind, gender and seed. Saved with
/// its owner (`companions::CompanionSave`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CompanionBody {
    pub(crate) kind: CreatureKind,
    pub(crate) gender: Gender,
    pub(crate) seed: Seed,
    /// A hireling's quality, raising every attribute.
    pub(crate) quality: shared::item::Quality,
    /// A hireling's job: its weapon added to what it rolls, its magic's
    /// style.
    pub(crate) job: Option<shared::companion::Job>,
}

/// A creature of `kind` rolled from `seed`, standing at `cell`, of `gender`
/// (its attributes' gender bonus and its looks fitted to it), carrying no
/// money.
pub(crate) fn spawn_as(seed: Seed, kind: CreatureKind, gender: Gender, cell: (i64, i64)) -> Spawn {
    let mut spawn = spawn_at(seed, kind, 0, cell);
    if spawn.gender != gender {
        let (rolled, own) = (spawn.gender.bonus(), gender.bonus());
        for which in shared::sheet::Attribute::ALL {
            let now = spawn
                .attributes
                .get(which)
                .saturating_sub(rolled.get(which));
            spawn.attributes.set(which, now + own.get(which));
        }
        spawn.gender = gender;
        spawn.appearance = spawn.appearance.fitted(spawn.kind, gender);
    }
    spawn.coins = 0;
    spawn
}

/// The band every companion of `owner` is in (owner: "a mob whose band is
/// its owner's"): two of one kind with one owner are kin.
pub(super) fn owners_band(owner: Id) -> Band {
    Band(owner.seed().derive("companions").value())
}

/// A companion as a mob, standing at `cell`, dressed in `gear` as saved
/// (PR 13), else in what it was rolled with, its food foraged near world map
/// point `at`.
pub(crate) fn companion_mob(
    world: &ServerWorld,
    (id, at): (Id, (i64, i64)),
    body: CompanionBody,
    (tie, gear): (Tie, Option<shared::item::Inventory>),
    cell: (i64, i64),
) -> Mob {
    let mut spawn = Spawn {
        number: ESCORT_NUMBER,
        band: owners_band(tie.owner),
        penned: false,
        void: false,
        boss: None,
        ..spawn_as(body.seed, body.kind, body.gender, cell)
    };
    if let Some(job) = body.job {
        job.with_gear(&mut spawn.gear);
    }
    spawn.attributes = shared::companion::board::with_quality(spawn.attributes, body.quality);
    let saved = gear.is_some();
    let carrying = gear.unwrap_or_else(|| {
        dressed(
            spawn.kind,
            &spawn.attributes,
            &spawn.gear,
            0,
            world.made_now(),
            &world.habitat_at(at),
        )
    });
    // A pet carries only in its tack (companions' home plan PR 9).
    let mut carrying = carrying;
    if tie.kind == shared::companion::CompanionKind::Pet {
        carrying.as_pet();
    }
    let fearless = world.populations.1.of(body.kind).drives.courage >= 100;
    let kit = match tie.kind {
        shared::companion::CompanionKind::Hireling => {
            let kit = super::companion_kit(&world.populations.5, (id, tie.owner), body);
            let kit = match saved {
                true => kit.with_gear(super::gear_kinds(&carrying)),
                false => kit,
            };
            // A thinker by its skills, once it has a sheet (PR 4), casting
            // what its spellbook lets it (PR 5).
            match (&tie.skills, &tie.spellbook) {
                (Some(sheet), Some(book)) => (kit.with_skills(sheet))
                    .with_spells(super::book_roles(book, sheet, &world.populations.5)),
                (Some(sheet), None) => kit.with_skills(sheet),
                (None, _) => kit,
            }
        }
        _ => tie.kit,
    };
    let script = kit.script_now(body.job.map(shared::companion::Job::script));
    Mob {
        memory: Memory::default(),
        companion: Some(Tie {
            fearless,
            kit,
            script,
            job: body.job,
            gear: Some(carrying.clone()),
            gear_changed: false,
            ..tie
        }),
        ..Mob::new(id, &spawn, &carrying, 0)
    }
}
