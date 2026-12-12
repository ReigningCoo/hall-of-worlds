//! Bash (shields plan PR 7, owner 2026-12-01): a blow with the shield held,
//! learned on first holding one. An unarmed blow on the Unarmed skill, its
//! harm between a fist's and a club's by the shield's weight, blunt with stab
//! added by a spiked boss, spikes, a point, prongs or horns
//! (`ShieldForm::bash_split`). A hit puts the target's next action back a
//! little (`BASH_STAGGER`). Not dual wielding: the main hand's attacks are
//! unchanged. First guesses, to balance by playing.

use crate::hit_location::Striker;
use crate::rng::Rng;
use crate::vitals::Points;

use super::{
    Blow, Fighter, HeldShield, Hit, Placed, Swing, Weapon, WeaponWear, attack_cost, quality_factor,
    roll_blow, sector_of, skill_percent, wind_up,
};

/// A bash with the lightest shield takes this much longer than a punch, per
/// mille: shoving a shield is slower than a jab.
pub const BASH_COST_PER_MILLE: u32 = 1500;

/// What the heaviest shields add to that, per mille: they are slower still.
pub const BASH_HEAVY_COST: u32 = 500;

/// A shield this heavy or more bashes as hard as a club (`BASH_CLUB_HARM`).
pub const BASH_HEAVY_GRAMS: u32 = 6000;

/// What a bash with the heaviest shields does, per mille of a punch: about a
/// club's blow (a 1.2 kg club's is about 2.3 times a fist's).
pub const BASH_CLUB_HARM: u64 = 2300;

/// The energy a hit takes from its target, putting its next action back:
/// 0.4 s at normal speed (`energy::NORMAL_SPEED`).
pub const BASH_STAGGER: u32 = 1680;

/// How heavy a shield is for a bash, per mille of `BASH_HEAVY_GRAMS`.
fn heft(shield: &HeldShield) -> u64 {
    u64::from(shield.grams.min(BASH_HEAVY_GRAMS)) * 1000 / u64::from(BASH_HEAVY_GRAMS)
}

/// What a bash with this shield does, per mille of a punch: a fist's at no
/// weight up to a club's at `BASH_HEAVY_GRAMS`, by its quality.
pub fn bash_harm_per_mille(shield: &HeldShield) -> u64 {
    let harm = 1000 + (BASH_CLUB_HARM - 1000) * heft(shield) / 1000;
    harm * quality_factor(shield.quality) / 1000
}

impl Fighter<'_> {
    /// What a bash strikes with: unarmed (the Unarmed skill, a fist's reach)
    /// with the held shield's split. `None` with no shield held.
    fn bash_weapon(&self) -> Option<(Weapon, HeldShield)> {
        let shield = self.wielded.shield?;
        // It strikes as hard as the shield is, and as well as it works.
        let weapon = Weapon {
            split: shield.bash,
            wear: WeaponWear {
                hardness: shield.hardness,
                working: shield.working,
                armour: 1000,
            },
            ..Weapon::UNARMED
        };
        Some((weapon, shield))
    }

    /// A bash with the held shield: an unarmed attack's cost by agility and
    /// the Unarmed skill, `BASH_COST_PER_MILLE` as long and more for a heavy
    /// shield, slower to wind up while Defend recharges (`Guard::wind_up`).
    /// `None` with no shield held.
    pub fn bash(&self) -> Option<Swing> {
        let (weapon, shield) = self.bash_weapon()?;
        let skill = skill_percent(self.value(weapon.attack_skill(self.kind)));
        let cost = attack_cost(&weapon, self.attributes.agility, skill, None);
        let per_mille =
            u64::from(BASH_COST_PER_MILLE) + u64::from(BASH_HEAVY_COST) * heft(&shield) / 1000;
        let cost = (u64::from(cost) * per_mille / 1000) as u32;
        let (cost, wind_up) = self.guard.wound_up(cost, wind_up(cost));
        Some(Swing {
            weapon,
            off_hand: false,
            cost,
            wind_up,
        })
    }

    /// What a bash does to `defender`: an unarmed blow by the Unarmed skill's
    /// power against their Defence, × `bash_harm_per_mille`, landing by the
    /// arm's reach as its split says. Nothing with no shield held.
    pub fn bash_harm(&self, defender: &Fighter, placed: Option<&Placed>, rng: &mut Rng) -> Hit {
        let Some((weapon, shield)) = self.bash_weapon() else {
            return Hit::NONE;
        };
        let block = defender.block(sector_of(placed), &weapon);
        let blow = Blow {
            weapon,
            strength: self.attributes.strength,
            luck: roll_blow(rng),
            hand: 1000,
            attack: self.attack_power(&weapon),
            defence: block.power * defender.guard.defence / 1000,
        };
        let per_mille = bash_harm_per_mille(&shield);
        let harm = u64::from(blow.harm().0) * per_mille / 1000;
        let skill = weapon.attack_skill(self.kind);
        let striker = (&weapon, skill, Striker::of_kind(self.kind));
        let landing = self.land(striker, harm, defender, placed, rng);
        let harm = landing.harm.min(u64::from(u32::MAX)) as u32;
        Hit {
            harm: Points(self.guard.blow(defender.guard, harm)),
            struck: landing.struck,
            natural: landing.natural,
            hidden: landing.hidden,
            skilled: landing.skilled,
            skill: landing.skill,
            shield: block.shield,
            met: block.met(landing.met, blow.kept_off() * per_mille / 1000),
        }
    }
}
