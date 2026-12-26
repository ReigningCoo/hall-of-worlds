//! Where a blow lands and what its armour leaves of it (weapon damage and armour
//! plan PR 4): the places the attacker reaches (`hit_location`), one chosen and
//! a damage type by aim (`aim`), the place's damage multiplier, then the armour
//! over it layer by layer, then the defender's own coat (`protection::through`,
//! `natural_guard`).

use super::aim::{aim, best_type, choose_place, choose_type};
use super::critical::rolls_skill_critical;
use super::hidden::hidden_strike;
use super::{Fighter, Met, Placed, Struck, Weapon, skill_percent};
use crate::hit_location::{Approach, Reached, Striker, hit_parts_in, reachable, size_shares};
use crate::protection::{guards_on, natural_guard, through_met};
use crate::rng::Rng;
use crate::skill::SkillId;

/// What is left of a blow where it landed.
pub(super) struct Landing {
    pub harm: u64,
    pub struck: Option<Struck>,
    pub natural: bool,
    /// By the weapon's hidden part.
    pub hidden: bool,
    /// A critical by skill (`critical::rolls_skill_critical`).
    pub skilled: bool,
    /// The weapon skill it was struck with, as a percentage.
    pub skill: u64,
    /// The armour it met there (durability plan PR 3).
    pub met: Met,
}

impl Fighter<'_> {
    /// Lands `harm` (past Defence) from `weapon`, aimed by `skill`, struck
    /// from `striker` (an arm or head, or a leg for a kick), on `defender`:
    /// where, how, and what is left through its armour and its own coat. With
    /// no `placed`, or nothing in reach by it, anywhere on it may be struck.
    pub(super) fn land(
        &self,
        (weapon, skill, striker): (&Weapon, Option<SkillId>, Option<Striker>),
        harm: u64,
        defender: &Fighter,
        placed: Option<&Placed>,
        rng: &mut Rng,
    ) -> Landing {
        let defence = skill_percent(defender.value(defender.wielded.main.defence_skill()));
        let skill = skill_percent(self.value(skill));
        let skilled = rolls_skill_critical(skill, defence, rng);
        let parts = hit_parts_in(defender.kind, defender.form);
        let mut reached = match (placed, striker) {
            (Some(placed), Some(striker)) => {
                let approach = Approach::new(
                    striker,
                    &placed.attacker,
                    weapon,
                    &placed.target,
                    placed.heading,
                );
                reachable(&parts, &approach)
            }
            _ => Vec::new(),
        };
        if reached.is_empty() {
            reached = parts
                .iter()
                .map(|part| Reached {
                    part: *part,
                    lunge: false,
                    natural: true,
                })
                .collect();
        }
        if reached.is_empty() {
            return Landing {
                harm,
                struck: None,
                natural: true,
                hidden: false,
                skilled,
                skill,
                met: Met::FLESH,
            };
        }
        let guards: Vec<_> = reached
            .iter()
            .map(|r| {
                let mut guards = guards_on(defender.worn, &r.part, defender.attributes);
                guards.extend(natural_guard(defender.kind, &r.part));
                guards
            })
            .collect();
        let best: Vec<_> = guards.iter().map(|g| best_type(&weapon.split, g)).collect();
        let vulnerable: Vec<u64> = reached
            .iter()
            .zip(&best)
            .map(|(r, (_, through))| u64::from(r.part.damage()) * through / 1000)
            .collect();
        let aim = aim(skill, defence);
        let shares = size_shares(&reached);
        let at = choose_place(&shares, &vulnerable, aim, rng);
        let weakest = (0..reached.len()).max_by_key(|&i| (vulnerable[i], shares[i])) == Some(at);
        let hidden = hidden_strike(weapon, skill, weakest, &guards[at], best[at].1);
        let damage = match hidden {
            Some(kind) => kind,
            None => choose_type(&weapon.split, best[at].0, aim, rng),
        };
        let part = reached[at].part;
        let harm = harm * u64::from(part.damage()) / 1000;
        let (left, met) = through_met(&guards[at], damage, harm, rng);
        Landing {
            harm: left,
            struck: Some(Struck {
                part: part.kind,
                side: part.side,
                damage,
            }),
            natural: reached[at].natural,
            hidden: hidden.is_some(),
            skilled,
            skill,
            met,
        }
    }
}
