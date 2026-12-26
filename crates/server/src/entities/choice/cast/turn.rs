//! A caster mob's turn: standing still while its spell is under way; else,
//! every so often, its casts scored (`cast_options`) and the best begun, its
//! enemy kept at a range as an archer's is (`keep_range`, stepping back);
//! `None` to fight or go about its business as any mob.

use std::collections::BTreeSet;

use shared::behaviour::{Behaviours, Relation};
use shared::combat::Body;
use shared::dungeon::Level;
use shared::grimoire::{Grimoire, Role};
use shared::id::Id;
use shared::relief::Relief;
use shared::spell::{CAST_COST, Spell, Where};
use shared::vitals::{Points, Vital};

use super::super::super::archer::{TOO_NEAR, keep_range, step_back};
use super::super::super::breath::Breathing;
use super::super::super::think::{IN_FIGHT, Intention};
use super::super::super::{ATTACK_GAP, Doing, Mob, Spot, Taken, cells_apart};
use super::super::hurt;
use super::ask::CastAsk;
use super::kept::{Kept, cursed};
use super::need::saves_heal;
use super::options::{CastOption, View, cast_options};

/// How often a caster mob thinks of casting, in ticks: twice a second.
const THINK_EVERY: u64 = IN_FIGHT;
/// It heals and wards friends no further than this many cells.
const FRIENDS_WITHIN: i64 = 8;

/// What casting needs of the level and the server, for a mob's turn.
pub(in crate::entities) struct CastTurn<'a> {
    pub grimoire: &'a Grimoire,
    pub behaviours: &'a Behaviours,
    /// The mobs with a spell under way (`MobCasts`).
    pub casting: &'a BTreeSet<Id>,
    /// The level's mobs as they stood (`kept_of`).
    pub kept: &'a [Kept],
    /// How hurt each player is (`players_hurt`).
    pub players: &'a [(Id, i32)],
    /// The casts begun this turn, for the server to start.
    pub asks: &'a mut Vec<CastAsk>,
    /// The breaths coming out this turn (`breath`).
    pub breaths: &'a mut Vec<Breathing>,
    /// Whole game minutes, for mobs' ages (`Mob::stage`).
    pub minutes: u64,
}

impl<'a> CastTurn<'a> {
    pub(in crate::entities) fn new(
        (grimoire, behaviours): (&'a Grimoire, &'a Behaviours),
        (casting, kept, players): (&'a BTreeSet<Id>, &'a [Kept], &'a [(Id, i32)]),
        (asks, breaths): (&'a mut Vec<CastAsk>, &'a mut Vec<Breathing>),
        minutes: u64,
    ) -> Self {
        Self {
            grimoire,
            behaviours,
            casting,
            kept,
            players,
            asks,
            breaths,
            minutes,
        }
    }
}

/// `mob`'s turn as a caster: what it cost, or `None` to carry on as any mob.
pub(in crate::entities) fn cast_turn(
    mob: &mut Mob,
    (level, relief): (&Level, Option<&Relief>),
    spots: &[Spot],
    (tick, taken): (u64, &Taken),
    cast: &mut CastTurn,
) -> Option<u32> {
    if cast.casting.contains(&mob.id) {
        return Some(0);
    }
    // A hireling told not to cast (PR 12).
    if !mob.casts_spells() {
        return None;
    }
    if tick < mob.fight.cast.next_think {
        return None;
    }
    mob.fight.cast.next_think = tick + THINK_EVERY;
    let (enemy, fleeing) = match mob.doing {
        Doing::Going { after, gap, .. } | Doing::Following { after, gap, .. }
            if gap == ATTACK_GAP =>
        {
            (Some(after), false)
        }
        Doing::Guarding { against, .. } => (Some(against), false),
        Doing::Fleeing { from, .. } | Doing::Breakout { from, .. } => (Some(from), true),
        _ => return None,
    };
    let mut magic = mob.magic(cast.grimoire)?;
    // A hireling likes the spells its script does (PR 12).
    magic.style = mob.magic_style(magic.style);
    let view = view(mob, (level, relief), spots, enemy, fleeing, cast, tick);
    let options = cast_options(&magic, &view);
    (mob.scores).set_casts(options.iter().map(|option| option.scored));
    let best = options.first()?.clone();
    let known = magic.spells.get(usize::from(best.spell))?;
    if let Some(cost) = keep_away(mob, level, (&known.spell, best.role), &view, taken) {
        mob.acts(Intention::KeepRange);
        return Some(cost);
    }
    mob.acts(Intention::Cast(best.role));
    remember(mob, &best, tick, spots);
    cast.asks.push(CastAsk {
        mob: mob.id,
        spell: known.spell.clone(),
        skills: magic.skills,
        at: best.at,
    });
    Some(CAST_COST)
}

/// What `mob` sees as it thinks of casting at `tick`.
fn view<'a>(
    mob: &Mob,
    (level, relief): (&'a Level, Option<&Relief>),
    spots: &[Spot],
    enemy: Option<Id>,
    fleeing: bool,
    cast: &CastTurn,
    tick: u64,
) -> View<'a> {
    let me = Body::on(relief, mob.spot, mob.size());
    let enemy = enemy.and_then(|id| {
        let spot = spots.iter().find(|spot| spot.id == id)?;
        Some((id, Body::on(relief, spot.at, spot.kind.def().size)))
    });
    let friends = (cast.kept.iter())
        .filter(|one| one.id != mob.id && cells_apart(mob.position, one.position) <= FRIENDS_WITHIN)
        .filter(|one| {
            let relation = cast.behaviours.relation(mob.member(), one.member);
            let friend =
                matches!(relation, Relation::Kin | Relation::Ally) || mob.sides_with(one.id);
            friend && mob.target != Some(one.id)
        })
        .map(|one| {
            (
                one.id,
                Body::on(relief, one.spot, one.size),
                one.hurt,
                one.cursed,
            )
        })
        .chain(side_players(mob, relief, spots, cast))
        .collect();
    let limits = mob.limits();
    let attributes = mob.spells.attributes().unwrap_or(&mob.attributes);
    View {
        level,
        id: mob.id,
        me,
        hurt: hurt(mob, tick),
        cursed: cursed(mob),
        fleeing,
        enemy,
        friends,
        memory: mob.fight.cast,
        mana: mob.vitals.at(Vital::Mana, limits, tick),
        full: Points::whole(limits.mana),
        saves: saves_heal(mob.id, attributes.intellect),
        tick,
    }
}

/// A companion's owner and the other players on its side in sight, within
/// `FRIENDS_WITHIN`, as friends to heal (companions plan PR 12).
fn side_players<'a>(
    mob: &'a Mob,
    relief: Option<&'a Relief>,
    spots: &'a [Spot],
    cast: &'a CastTurn,
) -> impl Iterator<Item = (Id, Body, i32, bool)> + 'a {
    (spots.iter())
        .filter(move |spot| spot.member.is_none() && mob.sides_with(spot.id))
        .filter(move |spot| cells_apart(mob.position, spot.position) <= FRIENDS_WITHIN)
        .map(move |spot| {
            let hurt = (cast.players.iter())
                .find(|(id, _)| *id == spot.id)
                .map_or(0, |(_, hurt)| *hurt);
            let body = Body::on(relief, spot.at, spot.kind.def().size);
            (spot.id, body, hurt, false)
        })
}

/// Before harming or weakening from afar, it keeps its enemy at a range, as
/// an archer does: stepping back from one too near, and between casts from
/// one inside the range it keeps, never twice running. What the step cost.
fn keep_away(
    mob: &mut Mob,
    level: &Level,
    (spell, role): (&Spell, Role),
    view: &View,
    taken: &Taken,
) -> Option<u32> {
    let step = spell.first_where()?;
    let afar = matches!(step.place, Where::Missile | Where::Beam | Where::Point);
    let (_, them) = view.enemy.as_ref()?;
    if !afar || !matches!(role, Role::Harm | Role::Weaken) || !mob.keeps_range() {
        return None;
    }
    let apart = cells_apart(mob.position, them.at.cell());
    let reach = shared::spell::where_reach(step, &view.me, them);
    let stepped = std::mem::take(&mut mob.fight.cast.stepped);
    if apart > TOO_NEAR && (apart >= keep_range(reach) || stepped) {
        return None;
    }
    let cost = step_back(mob, level, them.at.cell(), taken)?;
    mob.fight.cast.stepped = true;
    Some(cost)
}

/// Remembers a ward, blessing or weakening; and that a player harmed or
/// weakened was attacked, so whatever they do now is self-defence.
fn remember(mob: &mut Mob, best: &CastOption, tick: u64, spots: &[Spot]) {
    match best.role {
        Role::Ward | Role::Bless => mob.fight.cast.guarded_at = Some(tick),
        Role::Weaken => mob.fight.cast.weakened = Some((best.at, tick)),
        _ => {}
    }
    if matches!(best.role, Role::Harm | Role::Weaken)
        && let Some(character) = spots
            .iter()
            .find(|spot| spot.id == best.at)
            .and_then(|spot| spot.character)
    {
        mob.memory.remember_attacking(character);
    }
}
