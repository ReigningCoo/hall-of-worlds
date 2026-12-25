//! Walking into reach before an ability chosen by hand (owner, 2026-11-27):
//! Attack, Kick and spells aimed at a target out of reach walk there first
//! (`player::Approach`), then are asked for as usual. Automatic ones only go
//! when in reach (`use_ability.rs`).

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::ability::{Ability, BarThing};
use shared::combat::{Body, Weapon, Wielded, reach_between, within};
use shared::id::Id;
use shared::item::Inventory;
use shared::sheet::Sheet;
use shared::spell::{Spell, where_reach};

use super::manual::Manual;
use super::spells::spell_of;
use crate::common::{CurrentDungeon, DrawnGround, Flies, Other, PlayerSize, SpotPosition};
use crate::player::{Approach, Approached, Player};

/// A walk into reach under way: what for, and which approach it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Going {
    pub(super) thing: BarThing,
    number: u32,
}

impl Going {
    /// `approach`, asked for so that `thing` can be done.
    pub(super) fn of(thing: BarThing, approach: &Approach) -> Self {
        Self {
            thing,
            number: approach.number,
        }
    }
}

/// How much nearer than the reach the player walks, in units: the server
/// sees the target a moment later than this client did.
pub(super) const MARGIN: u64 = 24;

/// How far a blow reaches with what is held: the shorter hand's weapon when
/// dual wielding, as hands take turns.
pub(super) fn weapon_reach(wielded: &Wielded) -> u64 {
    let main = wielded.main.reach();
    wielded.off.map_or(main, |off| main.min(off.reach()))
}

/// How near (between middles, in 3D) `me` must be to `them` for `thing` to
/// reach them, if it is aimed at them: Attack by the weapons held, Kick
/// barefoot, Bash and Tame by a fist's reach, a spell by its first where (none for one aimed at the caster).
pub(super) fn reach_needed(
    thing: BarThing,
    (sheet, wielded): (&Sheet, &Wielded),
    me: &Body,
    them: &Body,
) -> Option<u64> {
    match thing {
        BarThing::Ability(Ability::Attack) => {
            Some(reach_between(me.size, weapon_reach(wielded), them.size))
        }
        BarThing::Ability(Ability::Kick | Ability::Bash | Ability::Tame) => {
            Some(reach_between(me.size, Weapon::UNARMED.reach(), them.size))
        }
        BarThing::Spell(key) => spell_reach(spell_of(key, sheet)?, me, them),
        _ => None,
    }
}

/// How near a spell's first where must be to reach `them`; none for one aimed
/// at the caster.
fn spell_reach(spell: &Spell, me: &Body, them: &Body) -> Option<u64> {
    (spell.first_where())
        .filter(|step| !step.filters.caster)
        .map(|step| where_reach(step, me, them))
}

/// Where the player and everyone else stand, for reaching.
#[derive(SystemParam)]
pub(super) struct Reaching<'w, 's> {
    dungeon: Res<'w, CurrentDungeon>,
    ground: Res<'w, DrawnGround>,
    size: Res<'w, PlayerSize>,
    player: Query<'w, 's, &'static SpotPosition, With<Player>>,
    others: Query<
        'w,
        's,
        (
            &'static Other,
            &'static SpotPosition,
            Option<&'static Flies>,
        ),
        Without<Player>,
    >,
}

impl Reaching<'_, '_> {
    /// The player's body and `target`'s, if seen.
    pub(super) fn bodies(&self, target: Id) -> Option<(Body, Body)> {
        let relief = self.ground.relief.as_ref();
        let me = Body::on(relief, self.player.single().ok()?.0, self.size.0);
        let (other, at, flies) = (self.others.iter()).find(|(other, ..)| other.id == target)?;
        // A flyer high up is out of reach of blows (`shared::flight`); a
        // swimmer of all but those in the water (`shared::swim`).
        let them = Body::on(relief, at.0, other.size)
            .flying(flies.map(|flies| flies.0))
            .swimming(shared::swim::swims(other.kind));
        Some((me, them))
    }

    /// The level the player is on.
    pub(super) fn level(&self) -> &shared::dungeon::Level {
        &self.dungeon.level
    }

    /// The approach `thing` needs first: `target` is seen out of its reach.
    /// `spell`: the spell a `BarThing::Spell` casts (one in the book, or the
    /// design panel's), else `None`.
    pub(super) fn approach_for(
        &self,
        (thing, spell): (BarThing, Option<&Spell>),
        target: Option<Id>,
        (sheet, carried): (&Sheet, &Inventory),
    ) -> Option<Approach> {
        let target = target?;
        let (me, them) = self.bodies(target)?;
        let wielded = Wielded::of(carried);
        let reach = match spell {
            Some(spell) => spell_reach(spell, &me, &them),
            None => reach_needed(thing, (sheet, &wielded), &me, &them),
        }?;
        let reached = within(&self.dungeon.level, &me, &them, reach);
        (!reached).then(|| Approach::new(target, reach.saturating_sub(MARGIN)))
    }
}

/// An approach has ended: in reach, what waited is asked for (a frame later,
/// once the last stretch walked has gone to the server); given up, it is
/// dropped. One that another took the place of ends too, and is no matter.
pub(super) fn take_approached(
    mut approached: MessageReader<Approached>,
    mut manual: ResMut<Manual>,
) {
    for &Approached {
        number, reached, ..
    } in approached.read()
    {
        let Some(going) = manual.approaching.filter(|going| going.number == number) else {
            continue;
        };
        manual.approaching = None;
        if reached {
            manual.settle = true;
        } else {
            manual.queued.retain(|&one| one != going.thing);
        }
    }
}

#[cfg(test)]
mod tests;
