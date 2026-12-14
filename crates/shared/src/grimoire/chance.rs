//! Which mobs may cast, and how likely: only the peoples below (owner,
//! 2026-12-12; driders and centaurs from the bestiary plan, 2026-12-13;
//! human and elf mobs later), by their kind's Mind row.

use crate::creature::CreatureKind;
use crate::sheet::Row;

/// The kinds that may have casters among them.
pub const CASTER_KINDS: [CreatureKind; 7] = [
    CreatureKind::Kobold,
    CreatureKind::Goblin,
    CreatureKind::Orc,
    CreatureKind::Giant,
    CreatureKind::Lizardfolk,
    CreatureKind::Drider,
    CreatureKind::Centaur,
];

/// The most a kind's chance can be, in thousandths.
const MOST_PERMILLE: u32 = 400;

/// How likely a mob of this kind is to cast, in thousandths: 5 for each
/// point its Mind row (median plus kind bonus) averages over 70, at most
/// `MOST_PERMILLE`; none for kinds not in `CASTER_KINDS` (first guesses: a
/// person's 100 gives about 15%).
pub fn caster_permille(kind: CreatureKind) -> u32 {
    if !CASTER_KINDS.contains(&kind) {
        return 0;
    }
    let def = kind.def();
    let bonus = def.bonus();
    let total: u32 = Row::Mind
        .attributes()
        .iter()
        .map(|&which| u32::from(def.attributes.get(which)) + u32::from(bonus.get(which)))
        .sum();
    (total / 3)
        .saturating_sub(70)
        .saturating_mul(5)
        .min(MOST_PERMILLE)
}
