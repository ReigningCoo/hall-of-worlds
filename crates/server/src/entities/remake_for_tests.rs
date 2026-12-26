//! Making one of a level's mobs over, for tests that need a mob of their own
//! kind in their own place.

use shared::creature::CreatureKind;
use shared::facing::Heading;
use shared::id::Id;
use shared::item::Inventory;
use shared::sheet::Sheet;

use super::{Doing, Mob, Population};

impl Population {
    /// Mob `index` made over as a fresh `kind` at rest at `cell` (its home
    /// too), bare handed and as quick as its kind, for tests: nothing of what
    /// it was made with or did before, which can differ from run to run (its
    /// gear is rolled anew, and how long the level ran first varies). Its id is
    /// fixed by `index` (`remade_id`), and it faces the way a mob made with that
    /// id would, as ids decide blows' luck and a new mob's heading: a random id
    /// made tests pass or fail by chance.
    pub(crate) fn remake_for_test(
        &mut self,
        index: usize,
        kind: CreatureKind,
        cell: (i64, i64),
    ) -> &mut Mob {
        let mob = &mut self.mobs[index];
        let old = mob.id;
        self.due.retain(|&(_, due)| due != old);
        mob.id = remade_id(index);
        mob.heading = Heading(mob.id.0.as_u128() as u16);
        let empty = Inventory::default();
        mob.kind = kind;
        mob.put(cell);
        mob.home = cell;
        mob.doing = Doing::Idle;
        mob.target = None;
        mob.pacing = Default::default();
        // Nothing heard or seen yet, so no turn left over from the level's run.
        mob.wariness = Default::default();
        mob.energy = Default::default();
        mob.wielded = shared::combat::Wielded::of(&empty);
        mob.archery = None;
        // Both: effects work its speed out again from its own.
        mob.own_speed = Sheet::new(kind).speed(&empty);
        mob.speed = mob.own_speed;
        mob.slumber = shared::mob::hoards(kind).then(Default::default);
        mob.wings = super::flight::Wings::of(kind, mob.penned, mob.spot);
        &mut self.mobs[index]
    }
}

impl Population {
    /// Whether a noise was made at the middle of `cell` since its mobs last
    /// ran, for tests.
    pub(crate) fn heard_for_test(&self, cell: (i64, i64)) -> bool {
        let at = shared::spot::Spot::middle_of(cell);
        self.noises.iter().any(|made| made.noise.at == at)
    }
}

impl Mob {
    /// Its Health and what it is under, as text to compare, for tests.
    pub(crate) fn state_for_test(&self) -> [String; 2] {
        let health = format!("{:?}", self.vitals.health);
        [health, format!("{:?}", self.spells)]
    }
}

/// The id `remake_for_test` gives mob `index`: the same in every run.
fn remade_id(index: usize) -> Id {
    Id::for_test(0x7e57_0000 + index as u128)
}
