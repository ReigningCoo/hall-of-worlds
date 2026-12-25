//! A shield stopping a shot (shields plan PR 4, owner 2026-12-01): a chance
//! from how much of the body the held shield covers on the side the shot
//! comes from (`shield::cover_of`, by `shield_share` as a blow's block),
//! lowered when the shooter's skill is well above the bearer's with the
//! shield, and raised a lot when the bearer sees it coming (the shooter in
//! their field of view; for a mob, the creature it is fighting). A shot
//! stopped does no harm. From behind, a shield slung on the back (PR 6)
//! stops shots by its face as a held one would from the front.

use crate::body::Layout;
use crate::hit_location::Sector;
use crate::rng::Rng;
use crate::shield::{Family, MOST_COVER, cover_of};

use super::{Fighter, HeldShield, Shot, shield_share, skill_percent};

/// How much more likely a shot seen coming is stopped, per mille.
pub const SEEN_PER_MILLE: u64 = 1750;

/// The least the shooter's skill leaves of the chance, per mille: a master's
/// shot at a novice is stopped half as often, never less.
pub const SKILL_LEAST: u64 = 500;

/// The chance, per mille, a shield covering `cover` per mille of the front
/// (`share` of it counting from this side) stops a shot aimed with
/// `shooter` % skill at a bearer with `defence` % in the shield's leaf,
/// `seen` coming or not. At most `MOST_COVER`.
pub fn block_chance(cover: u32, share: u64, (shooter, defence): (u64, u64), seen: bool) -> u32 {
    let mut chance = u64::from(cover) * share / 1000;
    if shooter > defence {
        let ratio = (100 + defence) * 1000 / (100 + shooter);
        chance = chance * ratio.max(SKILL_LEAST) / 1000;
    }
    if seen {
        chance = chance * SEEN_PER_MILLE / 1000;
    }
    chance.min(u64::from(MOST_COVER)) as u32
}

impl Fighter<'_> {
    /// The chance, per mille, its shields stop `shot` by `shooter` from
    /// `sector`, `seen` coming or not, with the family of the shield that
    /// would: the held one (none from behind), or one slung on the back from
    /// behind, by its face (shields plan PR 6). 0 with neither.
    pub fn shot_block_chance(
        &self,
        shot: &Shot,
        shooter: &Fighter,
        sector: Sector,
        seen: bool,
    ) -> (u32, Option<Family>) {
        let (chance, shield) = self.shot_block_by(shot, shooter, sector, seen);
        (chance, shield.map(|shield| shield.family))
    }

    /// As `shot_block_chance`, with the shield itself: worn, it stops fewer;
    /// broken, none (durability plan PR 3).
    fn shot_block_by(
        &self,
        shot: &Shot,
        shooter: &Fighter,
        sector: Sector,
        seen: bool,
    ) -> (u32, Option<HeldShield>) {
        // A centaur's or scorpion man's is its upper body's.
        let layout = Layout::of(self.kind);
        let Some((frame, _)) = layout.and_then(|layout| layout.worn_frame()) else {
            return (0, None);
        };
        let held = (self.wielded.shield).map(|held| (held, shield_share(held.family, sector)));
        let slung = (self.wielded.slung)
            .filter(|_| sector == Sector::Rear)
            .map(|slung| (slung, 1000));
        let aimed = skill_percent(shooter.value(shot.skill));
        let mut best = (0, None);
        for (shield, share) in held.into_iter().chain(slung) {
            let cover = cover_of(shield.face_cm2, shield.size, (&frame, self.kind.def().size));
            let defence = skill_percent(self.value(shield.family.skill()));
            let chance = block_chance(cover, share, (aimed, defence), seen);
            // A raised guard (Defend) stops more, a pierced one fewer.
            let guarded = u64::from(chance) * self.guard.defence / 1000;
            let guarded = guarded * u64::from(shield.working) / 1000;
            let chance = guarded.min(u64::from(MOST_COVER)) as u32;
            if chance > best.0 {
                best = (chance, Some(shield));
            }
        }
        best
    }

    /// The shield that stops `shot` (`shot_block_chance`), rolled from `rng`.
    pub fn blocks_shot(
        &self,
        shot: &Shot,
        shooter: &Fighter,
        (sector, seen): (Sector, bool),
        rng: &mut Rng,
    ) -> Option<HeldShield> {
        let (chance, shield) = self.shot_block_by(shot, shooter, sector, seen);
        let stops = chance > 0 && rng.range_u64(0, 1000) < u64::from(chance);
        shield.filter(|_| stops)
    }
}
