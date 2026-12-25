//! A mob harmed by a player or another mob, by a blow or a spell: it loses the Health,
//! remembers who did it, does what its standing with them now says, and dies
//! if that was the last of it, eaten if a hunter killed it (`hunt`). Its band
//! and allies who see it join in (`defend`); a social one calls out, and its
//! band who hear come over (`curious`).

use shared::behaviour::Member;
use shared::combat::HarmKind;
use shared::creature::CreatureKind;
use shared::id::Id;
use shared::protocol::CharacterId;
use shared::vitals::Points;

use super::Doing;
use super::choice::{after_harm, friends_seen, others_of};
use super::curious::call_out;
use super::defend::rally;
use super::gear::{bury, record_of};
use crate::ServerWorld;
use crate::combat::{Harm, health_left};
use crate::storage::SiteId;

/// What a player (or another mob) did to a mob.
pub(crate) struct MobHit {
    pub harm: Points,
    /// Health left, per mille: none when it died.
    pub left: u16,
    /// What kind of creature it is.
    pub kind: CreatureKind,
    /// Where the blow struck, as the harmer said.
    pub struck: Option<shared::combat::Struck>,
    /// Whether the blow was within the striker's natural zone
    /// (`combat::Hit::natural`): set by `hit_mob`, true for anything else.
    pub natural: bool,
    /// What the blow met, for wearing the striker's things (durability plan
    /// PR 3): set by `hit_mob`, flesh for anything else.
    pub met: shared::combat::Met,
    /// Whether it was a critical, and what kind of harm (as `Harmer` said).
    pub critical: bool,
    pub how: HarmKind,
}

impl MobHit {
    /// What the harmer is told of it (`AbilityLanded`).
    pub(crate) fn landed(&self) -> shared::protocol::Landed {
        shared::protocol::Landed::Hit {
            harm: self.harm,
            left: self.left,
            struck: self.struck,
            critical: self.critical,
            kind: self.how,
        }
    }
}

/// Who harmed a mob, a player or another mob: who, where they stand, and what
/// they are.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Harmer {
    pub id: Id,
    pub position: (i64, i64),
    pub kind: CreatureKind,
    /// A mob's race and band (mob behaviour plan PR 4); `None` for a player.
    pub member: Option<Member>,
    /// Where its blow struck (`None` for spells), for those who see it.
    pub struck: Option<shared::combat::Struck>,
    /// Whether the harm was a critical, and what kind it was, for those told.
    pub critical: bool,
    pub how: HarmKind,
}

impl Harmer {
    /// The same harmer, for a poison of theirs working on its own: no blow,
    /// no critical, and told to everyone who sees it, the harmer too.
    pub(crate) fn poisoning(self) -> Self {
        Self {
            struck: None,
            critical: false,
            how: HarmKind::Poison,
            ..self
        }
    }

    /// The same harmer, for a wound of theirs bleeding (`bleed.rs`): told as
    /// a poison is, as bleeding.
    pub(crate) fn bleeding(self) -> Self {
        Self {
            how: HarmKind::Bleed,
            ..self.poisoning()
        }
    }
}

/// A mob on `place` (whose own level is `here_index`) takes `harm` from a
/// player or another mob: it is harmed, remembers it (`Memory::remember_harm`, saved), does
/// what its standing with them now says (`choice::after_harm`), and dies if that was
/// the last of its Health. `None` if it is no longer there.
pub(crate) fn harm_mob(
    world: &mut ServerWorld,
    (place, here_index): ((SiteId, u32), u32),
    mob: Id,
    harm: Points,
    by: Harmer,
    tick: u64,
) -> Option<MobHit> {
    let behaviours = world.populations.1.clone();
    let population = world.populations.0.get_mut(&place)?;
    let others = others_of(&population.mobs);
    let one = population.mobs.iter_mut().find(|one| one.id == mob)?;
    // A companion is never harmed by its own side, nor once knocked out.
    if one.knocked_out() || one.sides_with(by.id) {
        return None;
    }
    let companion = one.companion().is_some();
    let (guard, kept) = (one.is_guard(), one.is_kept());
    let limits = one.limits();
    one.vitals.hurt(harm, limits, tick, 0);
    if harm != Points::ZERO {
        // Any harm takes a Calm off before it decides what to do.
        one.uncalm(tick);
    }
    let mut left = health_left(&one.vitals, limits, tick);
    let (kind, size) = (one.kind, one.size());
    one.harmed_by.harmed(by.id, tick);
    one.note_fight_harm(harm, tick);
    // It turns to whoever harmed it, and knows they are there.
    one.face(shared::spot::Spot::middle_of(by.position));
    one.noticed(by.id, tick);
    if harm != Points::ZERO {
        // Hurt, a social one calls out: its band who hear come (`curious`).
        call_out(&mut population.noises, one, &behaviours);
        // A harmer is told by `AbilityLanded`, unless a poison worked alone.
        let told = matches!(by.how, HarmKind::Blow | HarmKind::Magic).then_some(by.id);
        world.harmed.push(Harm {
            id: mob,
            harm,
            left,
            told: [told, None],
            struck: by.struck,
            critical: by.critical,
            how: by.how,
        });
        // A cut or stab leaves blood under it (combat feedback plan PR 4), and
        // so does every beat of a bleeding wound (PR 5).
        let level = (place.0, here_index);
        match by.how {
            HarmKind::Bleed => world.blood.spill(level, one.spot, harm, tick),
            _ => (world.blood).spill_struck(level, one.spot, (harm, by.struck), tick),
        }
    }
    // A player's entity id is their character's; a mob is remembered by its
    // own id the same way (`foes.rs`).
    let character = CharacterId(by.id);
    let start = one.start_towards(&by, &behaviours);
    one.memory.remember_harm(character, harm, start);
    let feeling = one.feeling_about(&by, &behaviours);
    let at_rest = one.doing == Doing::Idle;
    let friends = friends_seen(one, &population.level, &others, &behaviours);
    let def = behaviours.of(kind);
    let (doing, scores) = after_harm(one, &by, feeling, (def, friends), tick);
    one.scores = scores;
    one.wake(super::think::Wake::Harmed);
    if let Some(doing) = doing {
        one.doing = doing;
        one.target = doing.target();
        if at_rest && doing != Doing::Idle {
            let due = one.next_due(tick);
            population.due.insert((due, mob));
        }
    }
    let keep = (one.id, one.home_level, one.home);
    let (memory, kept_with) = (one.memory.clone(), one.kept_with(place.0));
    let dead = one.health(tick) == Points::ZERO;
    if dead && companion {
        // Knocked out where it falls, never killed (`companion`).
        one.note_knocked_out();
        one.knock_out();
    }
    // Killed by a hunter, it is eaten: nothing is left of it (`hunt`).
    let eaten = dead && !companion && super::hunt::eaten(&behaviours, &by, kind);
    let lay = one.position;
    if guard {
        super::guards::rouse(&mut population.mobs);
    }
    // Its band and allies who see it come to its help.
    let rallied = rally(population, mob, &by, (&others, &behaviours), place.0, tick);
    if eaten {
        let due = &mut population.due;
        super::hunt::feast(&mut population.mobs, (mob, lay), by.id, tick, due);
    }
    // A companion is kept with its owner's character, not the site, and what
    // its site doesn't keep (`Mob::is_kept`: a quest's extra, a split-off half,
    // a dark gate's guard) leaves nothing there either.
    if !companion && kept {
        record_of(world, kept_with, keep).memory = memory;
    }
    for one in rallied {
        record_of(world, one.kept_with, one.keep).memory = one.memory;
    }
    if dead && !companion {
        bury(world, place, here_index, mob, !eaten);
    } else if let Some(half) = shared::mob::split_size(kind, size, by.struck, harm) {
        left = split_in_two(world, place, mob, half, (limits, tick)).unwrap_or(left);
    }
    Some(MobHit {
        harm,
        left,
        kind,
        struck: by.struck,
        natural: true,
        met: shared::combat::Met::FLESH,
        critical: by.critical,
        how: by.how,
    })
}

/// An ooze or slime cut: split in two (`split.rs`), what it was told it has
/// left made the first half's (55% of it). Its Health left, per mille.
fn split_in_two(
    world: &mut ServerWorld,
    place: (SiteId, u32),
    mob: Id,
    half: shared::creature::Size,
    (limits, tick): (shared::vitals::Limits, u64),
) -> Option<u16> {
    let population = world.populations.0.get_mut(&place)?;
    let other = super::split::split(population, mob, half, tick);
    let one = population.mobs.iter().find(|one| one.id == mob)?;
    let left = health_left(&one.vitals, limits, tick);
    // Off its own level, the new half has gone from there too.
    let home = (place.0, one.home_level);
    if other.is_some()
        && !one.way_back.is_empty()
        && let Some(home) = world.populations.0.get_mut(&home)
    {
        home.away += 1;
    }
    if let Some(told) = (world.harmed.iter_mut()).rfind(|harm| harm.id == mob) {
        told.left = left;
    }
    Some(left)
}
