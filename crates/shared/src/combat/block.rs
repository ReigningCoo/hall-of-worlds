//! Blocking by facing (shields plan PR 3, owner 2026-12-01): a held shield
//! defends by its Defence leaf from the front and the shield side (the off
//! hand, the left), at half from the weapon side, and not at all from behind;
//! a buckler, held out at arm's length, the same on both sides. The weapon
//! still parries from wherever it did, so without a shield nothing changes.
//! Flails and three-section staves swing round a shield, so it counts for
//! less against them (and they recover slower after each blow, `swing`).

use crate::body::Side;
use crate::hit_location::Sector;
use crate::shield::Family;

use super::{Fighter, Placed, Weapon, power};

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
/// Illusion), and whether its shield was what counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Block {
    pub power: u64,
    pub shield: bool,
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
    /// is higher (by `shield_share`, less against a flail).
    pub fn block(&self, sector: Sector, by: &Weapon) -> Block {
        let skill = self.wielded.main.defence_skill();
        let weapon = power(self.attributes, leans(skill), self.total(skill));
        let Some(held) = self.wielded.shield else {
            return Block {
                power: weapon,
                shield: false,
            };
        };
        let leaf = held.family.skill();
        let full = power(self.attributes, leans(leaf), self.total(leaf));
        let mut share = shield_share(held.family, sector);
        if by.rounds_shields() {
            share = share * ROUNDED_SHARE / 1000;
        }
        let shield = full * share / 1000;
        if share > 0 && shield >= weapon {
            Block {
                power: shield,
                shield: true,
            }
        } else {
            Block {
                power: weapon,
                shield: false,
            }
        }
    }
}

fn leans(skill: Option<crate::skill::SkillId>) -> &'static [crate::sheet::Attribute] {
    skill.map_or(&[], crate::skill::SkillId::leans)
}
