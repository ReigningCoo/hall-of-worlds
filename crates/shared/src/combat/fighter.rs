//! `Fighter`: one side of a fight as the rules see it, for working out each
//! attack's cost and harm the same way for players and mobs.

use crate::bonus::Raised;
use crate::creature::CreatureKind;
use crate::hit_location::{Sector, Striker};
use crate::item::Item;
use crate::rng::Rng;
use crate::sheet::{Attributes, DragonForm};
use crate::shield::Family;
use crate::skill::{SkillId, Skills};
use crate::vitals::Points;

use super::{
    Blow, Guard, Hit, Natural, Placed, Weapon, Wielded, attack_cost, off_hand_share, power,
    roll_blow, sector_of, skill_percent, wind_up,
};

/// How much practice each blow gives its skill: halved at each level up the
/// tree, so every level of a weapon's path (four under Combat) gains some. A
/// first guess, to balance by playing.
pub const PRACTICE_PER_BLOW: u32 = 8;

/// One side of a fight: what it is, how able, how skilled (mobs but hirelings
/// have no skills, so count from the floor) and what it holds.
pub struct Fighter<'a> {
    pub kind: CreatureKind,
    /// A dragon's form, for where blows land on it; `None` for any other.
    pub form: Option<DragonForm>,
    pub attributes: &'a Attributes,
    pub skills: Option<&'a Skills>,
    /// What its gear's quality bonuses add to its skills (none for mobs yet).
    pub raised: Raised,
    pub wielded: Wielded,
    /// What spells lying on it do to blows (Illusion, Curse, Stoneskin).
    pub guard: Guard,
    /// What it wears: its armour, where blows land on it (`protection`).
    pub worn: &'a [Item],
}

/// One attack: what it is made with and what it costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Swing {
    pub weapon: Weapon,
    /// With the off hand, when dual wielding.
    pub off_hand: bool,
    pub cost: u32,
    /// The part of `cost` waited before it lands.
    pub wind_up: u32,
}

/// A flail's or three-section staff's recovery after a blow, per mille of
/// another weapon's (the part of an attack after it lands): slower, for
/// swinging round shields (owner, 2026-12-01; a first guess).
pub const FLAIL_RECOVERY: u32 = 1200;

/// An attack's cost with its recovery (all but the wind-up) slowed for a
/// weapon that swings round shields.
fn recovered(weapon: &Weapon, cost: u32) -> u32 {
    if !weapon.rounds_shields() {
        return cost;
    }
    let wind_up = wind_up(cost);
    wind_up + (cost - wind_up) * FLAIL_RECOVERY / 1000
}

/// The `n`th natural blow of a kind with `extra` after its own.
fn natural_turn(kind: CreatureKind, extra: Option<Natural>, n: u64) -> Natural {
    let own = kind.natural_weapons();
    let turns = own.len() as u64 + u64::from(extra.is_some());
    let at = (n % turns) as usize;
    match own.get(at) {
        Some(&natural) => natural,
        None => extra.unwrap_or(own[0]),
    }
}

fn dual_skill() -> Option<SkillId> {
    SkillId::find("combat/melee/dual")
}

fn leans(skill: Option<SkillId>) -> &'static [crate::sheet::Attribute] {
    skill.map_or(&[], SkillId::leans)
}

impl<'a> Fighter<'a> {
    /// A mob: no skills or raised ones, so counting from the floor; wearing
    /// `worn`. A hireling's own sheet is set on `skills` after (companions'
    /// home plan PR 4).
    pub fn mob(
        kind: CreatureKind,
        attributes: &'a Attributes,
        wielded: Wielded,
        worn: &'a [Item],
        guard: Guard,
    ) -> Self {
        Self {
            kind,
            form: None,
            attributes,
            skills: None,
            raised: Raised::default(),
            wielded,
            guard,
            worn,
        }
    }
}

impl Fighter<'_> {
    /// A skill's value with what its gear raises it by (`Raised`).
    pub(super) fn value(&self, skill: Option<SkillId>) -> u32 {
        skill.map_or(0, |id| {
            let own = self.skills.map_or(0, |skills| skills.value(id));
            self.raised.value(id, own)
        })
    }

    /// The values along a skill's path, each raised (as `Skills::total`).
    pub(super) fn total(&self, skill: Option<SkillId>) -> u32 {
        skill.map_or(0, |id| {
            id.upwards().map(|node| self.value(Some(node))).sum()
        })
    }

    fn dual_percent(&self) -> Option<u64> {
        let dual = skill_percent(self.value(dual_skill()));
        self.wielded.is_dual().then_some(dual)
    }

    /// Its `n`th attack in a row: hands take turns when dual wielding, and
    /// with nothing in its hands its natural weapons take turns
    /// (`CreatureKind::natural_weapons`: a fist, a wolf's bite, horns). A
    /// knuckleduster held is a punch with it, never swapped for those.
    pub fn swing(&self, n: u64) -> Swing {
        self.swing_with(n, None)
    }

    /// `swing`, with a natural weapon of its own besides its kind's taking its
    /// turn after them (a giant red ant's sting, `behaviour::Breed::sting`).
    pub fn swing_with(&self, n: u64, extra: Option<Natural>) -> Swing {
        let (mut weapon, off_hand) = self.wielded.for_attack(n);
        if weapon.is_bare() {
            weapon = Weapon::natural(natural_turn(self.kind, extra, n));
        }
        let skill = skill_percent(self.value(weapon.attack_skill(self.kind)));
        let agility = self.attributes.agility;
        let cost = attack_cost(&weapon, agility, skill, self.dual_percent());
        // Slower to wind up while Defend recharges (`Guard::wind_up`).
        let (cost, wind_up) = (self.guard).wound_up(recovered(&weapon, cost), wind_up(cost));
        Swing {
            weapon,
            off_hand,
            cost,
            wind_up,
        }
    }

    /// How good it is at attacking with this weapon.
    pub fn attack_power(&self, weapon: &Weapon) -> u64 {
        let skill = weapon.attack_skill(self.kind);
        power(self.attributes, leans(skill), self.total(skill))
    }

    /// How good it is at defending against a blow by `by` from `sector`,
    /// with what is in its main hand or a held shield (`block`), and more
    /// under an Illusion.
    pub fn defence_power(&self, sector: Sector, by: &Weapon) -> u64 {
        self.block(sector, by).power * self.guard.defence / 1000
    }

    /// What its swing does to `defender`, with luck rolled from `rng`: where
    /// it lands (by where they stand, `placed`, and aim) and what its armour
    /// there leaves of it, less if it is cursed or `defender` has Stoneskin.
    pub fn harm(
        &self,
        swing: &Swing,
        defender: &Fighter,
        placed: Option<&Placed>,
        rng: &mut Rng,
    ) -> Hit {
        let block = defender.block(sector_of(placed), &swing.weapon);
        let hand = match (swing.off_hand, self.dual_percent()) {
            (true, Some(dual)) => off_hand_share(dual),
            _ => 1000,
        };
        let blow = Blow {
            weapon: swing.weapon,
            strength: self.attributes.strength,
            luck: roll_blow(rng),
            hand,
            attack: self.attack_power(&swing.weapon),
            defence: block.power * defender.guard.defence / 1000,
        };
        let harm = blow.harm();
        let skill = swing.weapon.attack_skill(self.kind);
        let weapon = (&swing.weapon, skill, Striker::of_kind(self.kind));
        let landing = self.land(weapon, u64::from(harm.0), defender, placed, rng);
        let harm = landing.harm.min(u64::from(u32::MAX)) as u32;
        Hit {
            harm: Points(self.guard.blow(defender.guard, harm)),
            struck: landing.struck,
            natural: landing.natural,
            hidden: landing.hidden,
            skilled: landing.skilled,
            skill: landing.skill,
            shield: block.shield,
            met: block.met(landing.met, blow.kept_off()),
        }
    }

    /// The skills a blow that lands practises: the weapon's, and dual wielding's
    /// with a weapon in each hand.
    pub fn practised_by(&self, swing: &Swing) -> Vec<SkillId> {
        let dual = dual_skill().filter(|_| self.wielded.is_dual());
        let weapon = swing.weapon.attack_skill(self.kind);
        weapon.into_iter().chain(dual).collect()
    }

    /// The skill being attacked practises: defending with what is held, the
    /// leaf of the shield that counted (`Hit::shield`), held or slung.
    pub fn practised_defending(&self, shield: Option<Family>) -> Option<SkillId> {
        match shield {
            Some(family) => family.skill(),
            None => self.wielded.main.defence_skill(),
        }
    }
}
