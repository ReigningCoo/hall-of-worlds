//! Kick: a blow with a foot, by anyone with legs. Slower than a punch and weaker
//! against creatures, as it shoves them a step away; better against things, as
//! doors are broken by it. First guesses, to balance by playing.

use crate::hit_location::Striker;
use crate::rng::Rng;
use crate::skill::SkillId;
use crate::vitals::Points;

use super::{
    Blow, Fighter, Hit, Placed, Swing, Weapon, attack_cost, power, roll_blow, sector_of,
    skill_percent, wind_up,
};

/// A kick takes this much longer than an unarmed attack, per mille: more than twice.
pub const KICK_COST_PER_MILLE: u32 = 2500;

/// What a kick does to a creature it shoves away, per mille of an unarmed blow;
/// one that can't be shoved takes twice that, still less than a punch.
pub const KICK_HARM_PER_MILLE: u64 = 400;

/// What a kick does to a thing (a door), against an unarmed blow with nothing
/// defending: it is made for it.
pub const KICK_FORCE_PER_MILLE: u64 = 2000;

/// The Kick skill.
pub fn kick_skill() -> Option<SkillId> {
    SkillId::find("combat/melee/kick")
}

impl Fighter<'_> {
    fn kick_power(&self) -> u64 {
        let skill = kick_skill();
        let total = self.total(skill);
        power(self.attributes, skill.map_or(&[], SkillId::leans), total)
    }

    /// What it kicks with: a foot, hooves, spurs (`CreatureKind::kick_with`).
    fn foot(&self) -> Weapon {
        Weapon::natural(self.kind.kick_with())
    }

    /// A kick: an unarmed attack's cost, by agility and the Kick skill, made
    /// `KICK_COST_PER_MILLE` as long.
    pub fn kick(&self) -> Swing {
        let value = self.value(kick_skill());
        let cost = attack_cost(
            &self.foot(),
            self.attributes.agility,
            skill_percent(value),
            None,
        );
        let cost = cost * KICK_COST_PER_MILLE / 1000;
        let (cost, wind_up) = self.guard.wound_up(cost, wind_up(cost));
        Swing {
            weapon: self.foot(),
            off_hand: false,
            cost,
            wind_up,
        }
    }

    /// What a kick does to `defender`: less if it shoves them away (`shoved`),
    /// twice that if it can't; landing by a leg's reach (`Striker::kick`, the
    /// arm's for a kind with no legs laid out), aimed by the Kick skill, as
    /// what it kicks with (hooves, spurs, a foot).
    pub fn kick_harm(
        &self,
        defender: &Fighter,
        shoved: bool,
        placed: Option<&Placed>,
        rng: &mut Rng,
    ) -> Hit {
        let share = if shoved {
            KICK_HARM_PER_MILLE
        } else {
            2 * KICK_HARM_PER_MILLE
        };
        let block = defender.block(sector_of(placed), &self.foot());
        let defence = block.power * defender.guard.defence / 1000;
        let blow = self.kick_blow(defence, rng);
        let harm = blow.harm();
        let striker = Striker::kick(self.kind).or_else(|| Striker::of_kind(self.kind));
        let foot = (&self.foot(), kick_skill(), striker);
        let landing = self.land(foot, u64::from(harm.0), defender, placed, rng);
        let harm = landing.harm.min(u64::from(u32::MAX)) as u32;
        let harm = self.guard.blow(defender.guard, harm);
        Hit {
            harm: Points((u64::from(harm) * share / 1000) as u32),
            struck: landing.struck,
            natural: landing.natural,
            hidden: landing.hidden,
            skilled: landing.skilled,
            skill: landing.skill,
            shield: block.shield,
            met: block.met(landing.met, blow.kept_off() * share / 1000),
        }
    }

    /// What a kick does to a thing, such as a door, in points of its toughness.
    pub fn kick_force(&self, rng: &mut Rng) -> Points {
        let harm = self.kick_blow(0, rng).harm();
        Points((u64::from(harm.0) * KICK_FORCE_PER_MILLE / 1000) as u32)
    }

    fn kick_blow(&self, defence: u64, rng: &mut Rng) -> Blow {
        Blow {
            weapon: self.foot(),
            strength: self.attributes.strength,
            luck: roll_blow(rng),
            hand: 1000,
            attack: self.kick_power(),
            defence,
        }
    }
}
