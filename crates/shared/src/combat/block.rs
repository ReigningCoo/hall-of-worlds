//! Blocking by facing (shields plan PR 3, owner 2026-12-01): a held shield
//! defends by its Defence leaf from the front and the shield side (the off
//! hand, the left), at half from the weapon side, and not at all from behind;
//! a buckler, held out at arm's length, the same on both sides. The weapon
//! still parries from wherever it did, so without a shield nothing changes.
//! Flails and three-section staves swing round a shield, so it counts for
//! less against them (and they recover slower after each blow, `swing`).
//! A shield slung on the back (PR 6) defends from behind at half its leaf's,
//! and takes something off the rest from the front and sides.

use crate::body::Side;
use crate::hit_location::Sector;
use crate::shield::{Family, SLUNG_FRONT_LOSS, SLUNG_SHARE, by_cover};

use super::{Fighter, HeldShield, Met, Placed, Weapon, power};

/// A shield's Defence counts this much, per mille, from the weapon side
/// (bucklers in full).
pub const WEAPON_SIDE_SHARE: u64 = 500;

/// What a shield keeps of its Defence, per mille, against a weapon that
/// swings round it (`Weapon::rounds_shields`): a quarter is lost.
pub const ROUNDED_SHARE: u64 = 750;

/// The shield's side: the off hand, the left (owner, 2026-12-01; nobody is
/// left or right handed, so the main hand is always the right).
pub const SHIELD_SIDE: Side = Side::Left;

/// How a fighter defends against one blow: its Defence power (before any
/// Illusion), and the family of the shield that counted, if one did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub power: u64,
    pub shield: Option<Family>,
    /// That shield, for what it met (durability plan PR 3).
    pub held: Option<HeldShield>,
}

impl Block {
    /// What a blow it defended met of the shield: which, how hard, and what it
    /// kept off (`kept`), on top of what the blow `met` where it landed.
    pub fn met(&self, met: Met, kept: u64) -> Met {
        match self.held {
            Some(shield) => Met {
                shield: Some(shield.id),
                blocked: kept,
                ..met.meeting(shield.hardness)
            },
            None => met,
        }
    }
}

/// Where a blow comes from: in front when nobody knows where anyone stands.
pub fn sector_of(placed: Option<&Placed>) -> Sector {
    placed.map_or(Sector::Front, |placed| {
        Sector::of(placed.heading, placed.target.at, placed.attacker.at)
    })
}

/// The share of a shield's Defence, per mille, that counts against a blow
/// from `sector`.
pub fn shield_share(family: Family, sector: Sector) -> u64 {
    match sector {
        Sector::Front => 1000,
        Sector::Flank(side) if side == SHIELD_SIDE => 1000,
        Sector::Flank(_) if family == Family::Buckler => 1000,
        Sector::Flank(_) => WEAPON_SIDE_SHARE,
        Sector::Rear => 0,
    }
}

impl Fighter<'_> {
    /// How it defends against a blow by `by` from `sector`: the weapon in its
    /// main hand by its Defence node, or a held shield by its leaf where that
    /// is higher (by `shield_share`, less against a flail), or from behind a
    /// slung one at half (`SLUNG_SHARE`). A slung shield is in the way from
    /// the front and sides: less of either there (`slung_loss`).
    pub fn block(&self, sector: Sector, by: &Weapon) -> Block {
        let skill = self.wielded.main.defence_skill();
        let loss = self.slung_loss(sector);
        let weapon = power(self.attributes, leans(skill), self.total(skill)) * loss / 1000;
        let held = (self.wielded.shield).map(|held| (held, shield_share(held.family, sector)));
        let slung = (self.wielded.slung)
            .filter(|_| sector == Sector::Rear)
            .map(|slung| (slung, SLUNG_SHARE));
        let mut best = Block {
            power: weapon,
            shield: None,
            held: None,
        };
        for (shield, mut share) in held.into_iter().chain(slung) {
            if by.rounds_shields() {
                share = share * ROUNDED_SHARE / 1000;
            }
            let leaf = shield.family.skill();
            let full = power(self.attributes, leans(leaf), self.total(leaf));
            // Worn, a shield defends less; broken, not at all.
            let power = full * share / 1000 * loss / 1000 * u64::from(shield.working) / 1000;
            if share > 0 && shield.working > 0 && power >= best.power {
                best = Block {
                    power,
                    shield: Some(shield.family),
                    held: Some(shield),
                };
            }
        }
        best
    }

    /// What a slung shield leaves of Defence power from `sector`, per mille:
    /// all of it from behind or with none slung, less by its size elsewhere
    /// (`SLUNG_FRONT_LOSS` for the largest).
    pub fn slung_loss(&self, sector: Sector) -> u64 {
        match self.wielded.slung {
            Some(slung) if sector != Sector::Rear => {
                1000 - by_cover(slung.face_cm2, SLUNG_FRONT_LOSS)
            }
            _ => 1000,
        }
    }
}

fn leans(skill: Option<crate::skill::SkillId>) -> &'static [crate::sheet::Attribute] {
    skill.map_or(&[], crate::skill::SkillId::leans)
}
