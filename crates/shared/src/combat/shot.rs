//! A shot or throw landing on a creature (ranged weapons plan PR 4): any of
//! its places facing where the shot came from, not limited by reach (ranged
//! weapons plan, owner), chosen by size and the shooter's aim with its skill;
//! a damage type by the shot's split; then the armour there, the creature's
//! own coat, Curse and Stoneskin, as a blow's (`landing`). Defence turns no
//! shot: missing is the flight's own (`ranged::deviate`). A fire arrow's
//! little fire harm goes on top, past armour. First, a held shield may stop
//! it (shields plan PR 4, `shot_block.rs`): then it does no harm at all.

use super::aim::{aim, best_type, choose_place, choose_type};
use super::critical::rolls_skill_critical;
use super::{Fighter, Hit, Met, Split, Struck, roll_blow, skill_percent};
use crate::facing::Heading;
use crate::hit_location::{Reached, Sector, hit_parts_in, size_shares};
use crate::protection::{guards_on, natural_guard, through_met};
use crate::rng::Rng;
use crate::skill::SkillId;
use crate::spot::Spot;
use crate::vitals::Points;

/// What arrives: its harm before luck, places and armour, how it harms, the
/// skill it was aimed by, and fire harm besides (thousandths of Health).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub harm: u64,
    pub split: Split,
    pub skill: Option<SkillId>,
    pub fire: u64,
    /// How hard its head is (steel 100): what it wears armour and shields by
    /// (durability plan PR 3).
    pub hardness: u16,
}

/// A shot that landed: as a blow's `Hit`, whether armour took something off
/// it (a hard hit, for breaking), and the fire harm it did. `blocked`: the
/// defender's shield stopped it (`Hit::shield`, no harm, no place struck).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShotHit {
    pub hit: Hit,
    pub armour: bool,
    pub fire: Points,
    pub blocked: bool,
}

impl ShotHit {
    /// A shot a shield of this family stopped: no harm, no place struck (a
    /// held or slung one, or one set on the ground: `placed_block`).
    pub fn stopped(family: crate::shield::Family) -> Self {
        Self {
            hit: Hit {
                shield: Some(family),
                ..Hit::NONE
            },
            armour: false,
            fire: Points(0),
            blocked: true,
        }
    }
}

impl Fighter<'_> {
    /// What `shot`, coming from `from`, does to `defender` standing at `at`
    /// facing `heading` (who saw it coming, or not: `seen`), with luck
    /// rolled from `rng`.
    pub fn shot_harm(
        &self,
        shot: &Shot,
        defender: &Fighter,
        ((from, at, heading), seen): ((Spot, Spot, Heading), bool),
        rng: &mut Rng,
    ) -> ShotHit {
        let sector = Sector::of(heading, at, from);
        if let Some(shield) = defender.blocks_shot(shot, self, (sector, seen), rng) {
            let mut stopped = ShotHit::stopped(shield.family);
            stopped.hit.met = Met {
                shield: Some(shield.id),
                blocked: shot.harm,
                ..Met::FLESH.meeting(shield.hardness)
            };
            return stopped;
        }
        let harm = shot.harm * roll_blow(rng) / 1000;
        let parts = hit_parts_in(defender.kind, defender.form);
        let mut reached: Vec<Reached> = (parts.iter())
            .filter(|part| sector.sees(part))
            .map(|&part| Reached {
                part,
                lunge: false,
                natural: true,
            })
            .collect();
        if reached.is_empty() {
            reached = (parts.iter())
                .map(|&part| Reached {
                    part,
                    lunge: false,
                    natural: true,
                })
                .collect();
        }
        // Shots aren't parried: their aim and luck are against no Defence.
        let skill = skill_percent(self.value(shot.skill));
        let skilled = rolls_skill_critical(skill, 0, rng);
        let (harm, struck, (armour, met)) = if reached.is_empty() {
            (harm, None, (false, Met::FLESH))
        } else {
            self.land_shot(shot, &reached, harm, defender, rng)
        };
        let harm = harm.min(u64::from(u32::MAX)) as u32;
        ShotHit {
            hit: Hit {
                harm: Points(self.guard.blow(defender.guard, harm)),
                struck,
                natural: true,
                hidden: false,
                skilled,
                skill,
                shield: None,
                met,
            },
            armour,
            fire: Points(shot.fire.min(u64::from(u32::MAX)) as u32),
            blocked: false,
        }
    }

    /// The place among `reached` it lands on, how, and what is left of
    /// `harm` there; whether armour took anything off.
    fn land_shot(
        &self,
        shot: &Shot,
        reached: &[Reached],
        harm: u64,
        defender: &Fighter,
        rng: &mut Rng,
    ) -> (u64, Option<Struck>, (bool, Met)) {
        let guards: Vec<_> = (reached.iter())
            .map(|r| {
                let mut guards = guards_on(defender.worn, &r.part, defender.attributes);
                guards.extend(natural_guard(defender.kind, &r.part));
                guards
            })
            .collect();
        let best: Vec<_> = guards.iter().map(|g| best_type(&shot.split, g)).collect();
        let vulnerable: Vec<u64> = (reached.iter().zip(&best))
            .map(|(r, (_, through))| u64::from(r.part.damage()) * through / 1000)
            .collect();
        let aim = aim(skill_percent(self.value(shot.skill)), 0);
        let at = choose_place(&size_shares(reached), &vulnerable, aim, rng);
        let damage = choose_type(&shot.split, best[at].0, aim, rng);
        let part = reached[at].part;
        let harm = harm * u64::from(part.damage()) / 1000;
        let (left, met) = through_met(&guards[at], damage, harm, rng);
        let struck = Struck {
            part: part.kind,
            side: part.side,
            damage,
        };
        (left, Some(struck), (left < harm, met))
    }
}
