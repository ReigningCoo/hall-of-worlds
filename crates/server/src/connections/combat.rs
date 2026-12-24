//! A player fighting: beginning an attack (never at their own companions),
//! its landing or fizzling, calling it off, being hit by mobs, being killed.

use bevy::prelude::*;
use shared::ability::Ability;
use shared::combat::{Body, Fighter, PRACTICE_PER_BLOW, Swing, Wielded, in_reach};
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::skill::{familiarity, taught};

use super::{Client, fell_tree};
use crate::combat::{Act, Pending, ticks_for};
use crate::entities::{StrikeWith, Striker, hit_mob};
use crate::{ServerWorld, companions};

impl Client {
    pub(super) fn fighter(&self) -> Fighter<'_> {
        Fighter {
            kind: self.inventory.creature,
            // With every bonus (`bonuses.rs`).
            attributes: &self.bonused.attributes,
            skills: Some(&self.sheet.skills),
            raised: self.bonused.raised.clone(),
            wielded: self.wielded(),
            guard: self.bonused.guard,
            worn: &self.inventory.worn,
        }
    }

    /// Begins a wind-up of theirs that lands at `pending.lands_at`.
    pub(crate) fn wind_up(&mut self, pending: Pending) {
        self.fight.pending = Some(pending);
    }

    /// What they hold: no shield guards them while one is set down or taken
    /// up (shields plan PR 8).
    fn wielded(&self) -> Wielded {
        let mut wielded = Wielded::of(&self.inventory);
        if let Some(Pending {
            act: Act::Shield(_),
            ..
        }) = self.fight.pending
        {
            wielded.shield = None;
        }
        wielded
    }

    /// As a defender at `tick`: their Defence lowered while out of position.
    pub(super) fn defender(&self, tick: u64) -> Fighter<'_> {
        let mut fighter = self.fighter();
        fighter.guard = self.fight.out_of_position.guard(fighter.guard, tick);
        fighter
    }

    /// A mob on the player's level where it stands, if it is there and in sight.
    pub(super) fn mob_in_sight(&mut self, world: &ServerWorld, mob: Id) -> Option<Body> {
        let visit = self.visit.as_mut()?;
        let population = world.populations.0.get(&visit.population())?;
        let one = population.mobs.iter().find(|one| one.id == mob)?;
        let (x, y) = one.position;
        let body = one.body(population.relief());
        visit.can_see(x, y).then_some(body)
    }

    /// The player's body where they stand, for reaching: `None` off levels.
    pub(super) fn body(&self, world: &ServerWorld) -> Option<Body> {
        let visit = self.visit.as_ref()?;
        let population = world.populations.0.get(&visit.population());
        let relief = population.and_then(|population| population.relief());
        Some(Body::on(relief, visit.spot(), self.size()))
    }

    /// Whether a swing from where they stand reaches `target` (`combat::in_reach`).
    pub(super) fn reaches(&self, world: &ServerWorld, target: &Body, swing: &Swing) -> bool {
        let (Some(visit), Some(me)) = (self.visit.as_ref(), self.body(world)) else {
            return false;
        };
        in_reach(visit.cells(), &me, swing.weapon.reach(), target)
    }

    /// Practises these skills fighting a creature of this kind at action tick
    /// `now`, keeping the sheet to be saved. A kind fought often teaches less
    /// (`skill::taught`); each skill takes one practice every 5 seconds, and each
    /// kind counts once in that time as a block fought. Using them keeps them
    /// from rusting, and wears down what they oppose (`Skills::used`).
    pub(super) fn practise(
        &mut self,
        skills: impl IntoIterator<Item = shared::skill::SkillId>,
        foe: CreatureKind,
        now: u64,
    ) {
        let familiar = familiarity(self.sheet.foes.of(foe).fought);
        let played = self.activity.played;
        for skill in skills {
            let value = self.sheet.skills.value(skill);
            let amount = taught(PRACTICE_PER_BLOW, familiar, value);
            let amount = self.learning.skills.take(skill, amount, now);
            self.sheet.skills.practise(skill, amount);
            self.sheet.skills.used(skill, played);
        }
        if self.learning.foes.take(foe, 1, now) > 0 {
            self.sheet.foes.fought(foe);
        }
        self.unsaved = true;
    }
}

/// Begins an ability asked for if it can be done now (Attack at a mob in sight
/// and reach, the rest in their files): whether the client stays, and the cost.
pub(super) fn start_ability(
    client: &mut Client,
    world: &mut ServerWorld,
    ability: Ability,
    target: Option<Id>,
) -> (bool, u32) {
    let can_use = ability.can_use(&client.inventory, &client.sheet)
        || (ability == Ability::Alchemy && super::alchemy_bench::can_use_at_bench(client, world));
    if ability.is_toggle() && can_use {
        return (client.toggle(ability), 0);
    }
    if !can_use || client.fight.pending.is_some() || companions::at_own(client, ability, target) {
        debug!("Not starting {ability:?}: can't, already winding up, or at one's own");
        return (true, 0);
    }
    // Using an ability on someone turns the player to them.
    if let Some(at) = target.and_then(|target| client.mob_in_sight(world, target))
        && !client.face_spot(at.at)
    {
        return (false, 0);
    }
    if let Some(started) = crafts::start_craft(ability, client, world, target) {
        return started;
    }
    match ability {
        Ability::Magic => return super::cast::start_cast(client, world, target),
        Ability::Kick => return super::kick::start_kick(client, world, target),
        Ability::Bash => return super::bash::start_bash(client, world, target),
        Ability::Defend => return super::defend::start_defend(client, world),
        Ability::DrawWeapon => return draw_weapon::start_draw(client, world),
        Ability::RangedAttack => return shoot::start_shot(client, world, target),
        Ability::CollectWater => return super::collect_water::start_collect(client, world),
        Ability::PressOil => return super::press_oil::choose_press(client, world, target),
        Ability::PressJuice => return super::press_juice::choose_juice(client, world, target),
        Ability::Ferment => return super::ferment::start_ferment(client, world),
        Ability::FellTree => return fell_tree::start_fell(client, world),
        Ability::CutKindling => return super::cut_kindling::start_cut(client, world, target),
        Ability::MakeCampfire => return super::campfire::start_fire(client, world),
        _ => {}
    }
    let (Ability::Attack, Some(target)) = (ability, target) else {
        debug!("Not starting {ability:?}: not done yet, or no target");
        return (true, 0);
    };
    let Some(at) = client.mob_in_sight(world, target) else {
        debug!("Not starting {ability:?}: {target:?} isn't in sight");
        return (true, 0);
    };
    let swing = client.fighter().swing(client.fight.attacks);
    if !client.reaches(world, &at, &swing) {
        debug!("Not starting {ability:?}: {target:?} is out of reach");
        return (true, 0);
    }
    let tick = world.action_clock.ticks();
    let lands_in = ticks_for(swing.wind_up, client.speed);
    client.fight.pending = Some(Pending {
        target,
        act: Act::Strike(swing),
        lands_at: tick + lands_in,
    });
    let limits = client.limits(tick);
    client.sheet.vitals.in_combat(limits, tick);
    // So the client knows it is fighting (no changing floors).
    client.send_vitals(tick);
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability,
        target: Some(target),
        lands_in: lands_in as u32,
        ready_in: ticks_for(swing.cost, client.speed) as u32,
    });
    (stayed, swing.cost)
}

/// Every tick: lands the player's ability once its wind-up is over, on its target
/// if still in sight and reach, or fizzles. `false` if the client has gone.
pub(super) fn land_ability(client: &mut Client, world: &mut ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(pending) = client.fight.pending.filter(|p| p.lands_at <= tick) else {
        return true;
    };
    client.fight.pending = None;
    if let Some(stayed) = crafts::land_craft((&pending.act, pending.target), client, world) {
        return stayed;
    }
    let swing = match pending.act {
        Act::Strike(swing) => swing,
        Act::Cast => return super::cast::land_cast(client, world),
        Act::Kick(swing) => return super::kick::land_kick(client, world, pending.target, swing),
        Act::Bash(swing) => return super::bash::land_bash(client, world, pending.target, swing),
        Act::Shoot => return shoot::land_shot(client, world, pending.target),
        Act::KickDoor(at) => return super::kick::land_door_kick(client, world, at),
        Act::CollectWater => return super::collect_water::land_collect(client, world),
        Act::PressOil => return super::press_oil::land_press(client, world),
        Act::PressJuice => return super::press_juice::land_juice(client, world),
        Act::Ferment => return super::ferment::land_ferment(client, world),
        Act::FellTree { at, ticks } => return fell_tree::land_fell(client, world, at, ticks),
        Act::CutKindling(log) => return super::cut_kindling::land_cut(client, world, log),
        Act::MakeCampfire(at) => return super::campfire::land_fire(client, world, at),
        Act::Extinguish(at) => return super::campfire::extinguish::land_out(client, world, at),
        Act::Shield(shield) => return crate::ground::land_shield(client, world, shield),
        _ => return true, // Landed by `crafts.rs` above.
    };
    client.fight.attacks += 1;
    let target = pending.target;
    let at = client.mob_in_sight(world, target);
    let reached = at.filter(|at| client.reaches(world, at, &swing));
    let (Some(_), Some(visit)) = (reached, client.visit.as_ref()) else {
        return client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(target),
            landed: Landed::Fizzled,
        });
    };
    let place = (visit.population(), visit.index());
    let visit_position = visit.position();
    let striker = Striker {
        id: client.entity_id(),
        position: visit_position,
        fighter: client.fighter(),
        swing,
        with: StrikeWith::Swing,
        body: client.body(world),
    };
    let practised = striker.fighter.practised_by(&swing);
    let Some(hit) = hit_mob(world, place, target, striker, tick) else {
        return true;
    };
    client.practise(practised, hit.kind, tick);
    let at = (place, visit_position);
    let coated = coated::after_blow(client, world, at, (target, &swing, &hit), tick);
    let worn = weapon_worn::after_blow(client, &swing, &hit.met);
    if coated || worn {
        client.send_inventory();
    }
    ensnare::after_blow(client, world, place.0, (target, &swing, &hit), tick);
    // A blow off their natural zone (legs, a lunge) leaves them open.
    client.fight.out_of_position.after(hit.natural, tick);
    debug!(
        "A player's blow did {:?} to {target:?}, {} per mille left",
        hit.harm, hit.left
    );
    let landed = hit.landed();
    client.send_sheet(tick)
        && client.link.send(&ServerMessage::AbilityLanded {
            who: None,
            target: Some(target),
            landed,
        })
}

/// Calls off an ability not yet landed, costing `CANCEL_PENALTY`. `false` if gone.
pub(super) fn cancel_ability(client: &mut Client, world: &ServerWorld) -> bool {
    let tick = world.action_clock.ticks();
    let Some(pending) = client.fight.pending.take_if(|p| p.lands_at > tick) else {
        return true;
    };
    super::cast::call_off(client, pending.act);
    client.call_off(tick, pending.target);
    if let Act::Shield(_) = pending.act {
        let news = shared::protocol::ShieldNews::CalledOff;
        return client.link.send(&ServerMessage::Shield(news));
    }
    client.link.send(&ServerMessage::AbilityLanded {
        who: None,
        target: Some(pending.target),
        landed: Landed::Cancelled,
    })
}

mod bleed;
mod coat;
mod coated;
mod crafts;
mod draw_weapon;
mod ensnare;
mod mob_blows;
mod shoot;
mod struck;
mod venom;
mod weapon_worn;
pub(crate) use bleed::{bleed, stanch};
pub(super) use coat::coat;
pub(crate) use mob_blows::take_mob_blows;
pub(crate) use shoot::{MobShots, fly_mob_shots, loose_mob_shots};
pub(super) use shoot::{Shooting, fly_shots};
pub(super) use struck::killed;
pub(crate) use struck::{die_of_poison, trapped};

#[cfg(test)]
mod alchemy_tests;
#[cfg(test)]
mod alcohol_tests;
#[cfg(test)]
mod alignment_tests;
#[cfg(test)]
mod bash_tests;
#[cfg(test)]
mod bench_alchemy_tests;
#[cfg(test)]
mod bleed_tests;
#[cfg(test)]
mod campfire_tests;
#[cfg(test)]
mod cast_at_item_tests;
#[cfg(test)]
mod cast_design_tests;
#[cfg(test)]
mod cast_timing_tests;
#[cfg(test)]
mod coat_tests;
#[cfg(test)]
mod collect_water_tests;
#[cfg(test)]
mod cook_tests;
#[cfg(test)]
mod craft_roll_tests;
#[cfg(test)]
mod death_tests;
#[cfg(test)]
mod draw_weapon_tests;
#[cfg(test)]
mod drink_tests;
#[cfg(test)]
mod elements_tests;
#[cfg(test)]
mod ensnare_tests;
#[cfg(test)]
mod extinguish_tests;
#[cfg(test)]
mod feed_yeast_tests;
#[cfg(test)]
mod fell_tree_tests;
#[cfg(test)]
mod fireplace_tests;
#[cfg(test)]
mod glass_pottery_tests;
#[cfg(test)]
mod grudge_tests;
#[cfg(test)]
mod heal_tests;
#[cfg(test)]
mod hearth_fire_tests;
#[cfg(test)]
mod jewellery_tests;
#[cfg(test)]
mod kick_tests;
#[cfg(test)]
mod leatherwork_tests;
#[cfg(test)]
mod merged_where_tests;
#[cfg(test)]
mod missile_tests;
#[cfg(test)]
mod mob_cast_tests;
#[cfg(test)]
mod place_shield_tests;
#[cfg(test)]
mod pour_tests;
#[cfg(test)]
mod press_juice_tests;
#[cfg(test)]
mod press_moromi_tests;
#[cfg(test)]
mod press_oil_tests;
#[cfg(test)]
mod repair_tests;
#[cfg(test)]
mod reset_tests;
#[cfg(test)]
mod smith_tests;
#[cfg(test)]
mod spread_tests;
#[cfg(test)]
mod tailor_tests;
#[cfg(test)]
mod tame_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod wear_tests;
#[cfg(test)]
mod woodwork_tests;
