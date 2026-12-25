//! The dead leaving their bodies (combat feedback plan PR 6): an animal's
//! with its parts to butcher, anyone's holding what they had, which lies on
//! the ground under it as a bag (`ground::lay_at`).

use shared::butchery::{Condition, Corpse, lies_bare};
use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::gender::Gender;
use shared::id::Id;
use shared::item::Item;
use shared::livestock::{Carcass, Stage, stage_of};
use shared::protocol::CorpseLook;
use shared::sheet::Appearance;
use shared::spot::Spot;

use super::CorpseSave;
use crate::ServerWorld;
use crate::entities::Mob;
use crate::storage::SiteId;

/// A mob that has died on this level (`place`'s site, its own level
/// `here_index`) leaves its body where it lay, holding `loot`: an animal
/// in the livestock or hunted table (`Carcass::of_kind`) with its parts, any
/// other animal's bare (`lies_bare`), and a person only if they had something.
/// A void creature (`Mob::void`) of any kind leaves its body alone: no parts,
/// and what it had is gone with it (owner).
pub(crate) fn leave(
    world: &mut ServerWorld,
    (site, here_index): (SiteId, u32),
    dead: &Mob,
    loot: Vec<Item>,
) {
    let minutes = world.minutes().max(0.0) as u64;
    let loot = if dead.void { Vec::new() } else { loot };
    let animal = Carcass::of_kind(dead.kind).filter(|_| !dead.void);
    let corpse = animal.map(|animal| {
        let condition = Condition::of(&animal, dead.id, dead.gender, minutes);
        let coat = dead.appearance.coat(dead.kind);
        let coat = coat.or_else(|| dead.appearance.skin(dead.kind));
        Corpse::new(&animal, dead.id, dead.kind.def().weight, condition).with_coat(coat)
    });
    let shown = Shown {
        kind: dead.kind,
        gender: dead.gender,
        appearance: dead.appearance.clone(),
        stage: stage_of(dead.kind, dead.id, minutes),
        heading: dead.heading,
        void: dead.void,
    };
    lie(
        (world, site, here_index),
        (dead.id, dead.spot),
        shown,
        corpse,
        loot,
    );
}

/// How a body looks, as it lies.
pub(crate) struct Shown {
    pub kind: CreatureKind,
    pub gender: Gender,
    pub appearance: Appearance,
    pub stage: Stage,
    pub heading: Heading,
    /// A void creature's (`Mob::void`).
    pub void: bool,
}

/// A body (`id`) lying at `at` on a level, with its parts (if an animal's)
/// and holding `loot` at its place. Nothing at all leaves nothing, but for a
/// void creature or an animal with nothing to butcher, whose body lies there
/// empty.
pub(crate) fn lie(
    (world, site, here_index): (&mut ServerWorld, SiteId, u32),
    (id, at): (Id, Spot),
    shown: Shown,
    corpse: Option<Corpse>,
    loot: Vec<Item>,
) {
    if corpse.is_none() && loot.is_empty() && !shown.void && !lies_bare(shown.kind) {
        return;
    }
    // One killed across the planet's seam lies where it is walked to.
    let at = world.on_ground(site, at);
    let look = CorpseLook {
        id,
        kind: shown.kind,
        gender: shown.gender,
        appearance: shown.appearance,
        stage: shown.stage,
        heading: shown.heading,
        at,
        void: shown.void,
        loot: false,
        parts: false,
        alive: false,
    };
    let died = crate::quests::unix_now().max(0) as u64;
    let corpse = corpse.unwrap_or_else(|| Corpse::bare(id));
    let level = world.site_mut(site).levels.entry(here_index).or_default();
    if !loot.is_empty() {
        crate::ground::lay_at(&mut level.ground, at, loot);
    }
    level.corpses.insert(
        id,
        CorpseSave {
            corpse,
            look,
            died,
            snared_until: None,
        },
    );
}
