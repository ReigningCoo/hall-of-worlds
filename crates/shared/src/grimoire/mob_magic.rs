//! `MobMagic`: one mob's magic, rolled from its id so nothing is saved:
//! whether it casts (by its kind's chance), its style, its Magic %, the
//! spells it knows from the grimoire (picked by its style, only ones it can
//! cast) and the skills that cast them.

use super::{Grimoire, GrimoireSpell, MagicStyle, Role, caster_permille};
use crate::behaviour::Member;
use crate::creature::CreatureKind;
use crate::id::Id;
use crate::rng::Rng;
use crate::skill::{SkillId, Skills};
use crate::spell::check;

/// The least Magic % a caster has: Missile and Touch unlocked.
pub const LEAST_MAGIC_PERCENT: u32 = 5;
/// The most: every where unlocked (Point from about 21%).
pub const MOST_MAGIC_PERCENT: u32 = 30;
/// The most spells a mob knows.
const MOST_SPELLS: u32 = 5;
/// Magic's branches, each at half the Magic %.
const BRANCHES: [&str; 4] = [
    "magic/arcane",
    "magic/divine",
    "magic/insight",
    "magic/form",
];

/// A caster mob's magic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MobMagic {
    pub style: MagicStyle,
    /// The `magic` node's own value, a whole percentage.
    pub magic_percent: u32,
    /// The spells it knows, the first picked first; every one passes
    /// `spell::check` for `skills`.
    pub spells: Vec<GrimoireSpell>,
    /// Magic, its branches, and every effect and where its spells use.
    pub skills: Skills,
}

impl MobMagic {
    /// The magic of the mob with this id and kind, from this grimoire; `None`
    /// for a mob that doesn't cast (or knows no spell it could cast).
    pub fn of(kind: CreatureKind, id: Id, grimoire: &Grimoire) -> Option<Self> {
        Self::rolled(kind, None, id, grimoire)
    }

    /// The magic of a band member: as `of`, but every member of a band that
    /// casts (hedge mages, `Member::magic`) does, in its band's style.
    pub fn of_member(member: Member, id: Id, grimoire: &Grimoire) -> Option<Self> {
        Self::rolled(member.kind, member.magic(), id, grimoire)
    }

    /// The magic of a hireling hired for a spell job (`companion::Job`):
    /// it always casts, in `style`, its first spell one of `role` where it
    /// knows one it can cast, so it has what its job needs.
    pub fn of_job(
        kind: CreatureKind,
        (style, role): (MagicStyle, Role),
        id: Id,
        grimoire: &Grimoire,
    ) -> Option<Self> {
        Self::rolled_with(kind, (Some(style), Some(role)), id, grimoire)
    }

    fn rolled(
        kind: CreatureKind,
        band_style: Option<MagicStyle>,
        id: Id,
        grimoire: &Grimoire,
    ) -> Option<Self> {
        Self::rolled_with(kind, (band_style, None), id, grimoire)
    }

    fn rolled_with(
        kind: CreatureKind,
        (band_style, first): (Option<MagicStyle>, Option<Role>),
        id: Id,
        grimoire: &Grimoire,
    ) -> Option<Self> {
        let mut rng = id.seed().derive("mob magic").rng();
        let chance = rng.range_u64(0, 1000);
        if band_style.is_none() && chance >= u64::from(caster_permille(kind)) {
            return None;
        }
        // A band's or kind's own style rolls nothing, so other kinds' rolls
        // don't move.
        let style = match band_style.or(MagicStyle::of_kind(kind)) {
            Some(style) => style,
            None => rng.pick_weighted(&MagicStyle::ROLLED),
        };
        let magic_percent = rng.range_u64(
            u64::from(LEAST_MAGIC_PERCENT),
            u64::from(MOST_MAGIC_PERCENT) + 1,
        ) as u32;
        let mut skills = Skills::default();
        skills.set_percent(node("magic"), magic_percent);
        for branch in BRANCHES {
            skills.set_percent(node(branch), (magic_percent / 2).max(1));
        }
        let picking = (style, first, magic_percent);
        let spells = pick_spells(grimoire, picking, &skills, &mut rng);
        if spells.is_empty() {
            return None;
        }
        for spell in &spells {
            for used in spell.skills_used() {
                let percent =
                    rng.range_u64(u64::from(magic_percent / 2), u64::from(magic_percent) + 11);
                if skills.percent(used) < percent as u32 {
                    skills.set_percent(used, percent as u32);
                }
            }
        }
        Some(Self {
            style,
            magic_percent,
            spells,
            skills,
        })
    }

    /// The spell it knows of this key.
    pub fn spell(&self, key: &str) -> Option<&GrimoireSpell> {
        self.spells.iter().find(|spell| spell.key == key)
    }
}

/// Up to 2 spells and one more for each 10 Magic %, at most `MOST_SPELLS`,
/// picked without repeats, more often the more the style likes them, among
/// those it can cast and likes at all; the first among those of role
/// `first`, if it is given and it can cast one.
fn pick_spells(
    grimoire: &Grimoire,
    (style, first, magic_percent): (MagicStyle, Option<Role>, u32),
    skills: &Skills,
    rng: &mut Rng,
) -> Vec<GrimoireSpell> {
    let mut left: Vec<(&GrimoireSpell, u64)> = grimoire
        .iter()
        .filter(|spell| check(&spell.spell, Some(skills)).is_ok())
        .map(|spell| (spell, u64::from(style.likes(&spell.roles))))
        .filter(|&(_, weight)| weight > 0)
        .collect();
    let wanted = (2 + magic_percent / 10).min(MOST_SPELLS) as usize;
    let mut spells = Vec::new();
    let firsts: Vec<(usize, u64)> = (left.iter().enumerate())
        .filter(|(_, (spell, _))| first.is_some_and(|role| spell.roles.contains(&role)))
        .map(|(at, &(_, weight))| (at, weight))
        .collect();
    if !firsts.is_empty() {
        let at = rng.pick_weighted(&firsts);
        spells.push(left.remove(at).0.clone());
    }
    while spells.len() < wanted && !left.is_empty() {
        let options: Vec<(usize, u64)> = left
            .iter()
            .enumerate()
            .map(|(at, &(_, weight))| (at, weight))
            .collect();
        let at = rng.pick_weighted(&options);
        spells.push(left.remove(at).0.clone());
    }
    spells
}

fn node(path: &str) -> SkillId {
    SkillId::find(path).expect("the skill tree has Magic and its branches")
}
