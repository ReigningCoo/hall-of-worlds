//! The players the arena plays (its bots), each in a style: what each does in
//! a tick, from what it sees, said to the server as any client would say it.
//! They see the world itself (the arena is all open ground), but act only by
//! messages, so the server checks them as it checks anyone.

use shared::ability::Ability;
use shared::dungeon::Level;
use shared::facing::Heading;
use shared::id::Id;
use shared::protocol::{ClientMessage, SpellbookAsk};
use shared::spell::Spell;
use shared::spot::Spot;

use super::BotView;
use super::kit::ARROWS;
use crate::entities::arena_view::MobView;

/// How a bot plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Style {
    /// Runs at the nearest mob and hits it.
    Rusher,
    /// Keeps its distance and shoots, stepping back from one too near.
    Archer,
    /// Keeps its distance and casts a harmful spell; hits when out of Mana.
    Caster,
    /// Stands at the edge unseen (god mode), so a scene of mobs alone is
    /// still a level in use.
    Watcher,
    /// Walks across the field to the far side, unarmed, never stopping or
    /// fighting (passing a hive's worker, `scenario::Layout::Passing`).
    Walker,
}

impl Style {
    /// Its name in replays and reports.
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Rusher => "rusher",
            Self::Archer => "archer",
            Self::Caster => "caster",
            Self::Watcher => "watcher",
            Self::Walker => "walker",
        }
    }
}

/// Never nearer than this to shoot or cast from.
const TOO_NEAR: i64 = 2;
/// Shoots or casts from as far as this.
const RANGE: i64 = 8;
/// Below this much Mana (per mille) a caster hits instead.
const LOW_MANA: u16 = 150;

/// One bot: its style and its moves' numbers.
pub(super) struct Bot {
    pub style: Style,
    /// A caster's spell.
    pub spell: Option<Spell>,
    /// Where a walker walks to.
    pub walk_to: Option<(i64, i64)>,
    steps: u32,
    /// Shots an archer has loosed: once its arrows are spent it closes in.
    shots: u32,
}

impl Bot {
    pub(super) fn new(style: Style, spell: Option<Spell>) -> Self {
        Self {
            style,
            spell,
            walk_to: None,
            steps: 0,
            shots: 0,
        }
    }

    /// What it says this tick, seeing itself as `me` and the mobs as `mobs`
    /// on `level`, with `taken` cells stood on.
    pub(super) fn decide(
        &mut self,
        me: &BotView,
        mobs: &[MobView],
        level: &Level,
        taken: &[(i64, i64)],
    ) -> Vec<ClientMessage> {
        let Some((_, at)) = me.on else {
            return Vec::new();
        };
        if me.busy || self.style == Style::Watcher {
            return Vec::new();
        }
        if self.style == Style::Walker {
            let Some(goal) = self.walk_to.filter(|&goal| goal != at) else {
                return Vec::new();
            };
            return (self.step(me, at, goal, true, (level, taken)))
                .into_iter()
                .collect();
        }
        let Some(mob) = (mobs.iter()).min_by_key(|mob| apart(at, mob.position)) else {
            return Vec::new();
        };
        let near = apart(at, mob.position);
        let target = Some(mob.id);
        let ranged = match self.style {
            Style::Archer if self.shots < ARROWS => Some(ClientMessage::UseAbility {
                ability: Ability::RangedAttack,
                target,
            }),
            Style::Caster if me.mana >= LOW_MANA => self
                .spell
                .clone()
                .map(|spell| ClientMessage::Spellbook(SpellbookAsk::CastDesign { spell, target })),
            _ => None,
        };
        let face = || Heading::of(mob.position.0 - at.0, mob.position.1 - at.1);
        match ranged {
            Some(_) if near <= TOO_NEAR => {
                match self.step(me, at, mob.position, false, (level, taken)) {
                    Some(step) => vec![step],
                    // Nowhere to go: stand and fight.
                    None => self.strike(face(), target, near),
                }
            }
            Some(shot) if near <= RANGE => {
                self.shots += u32::from(self.style == Style::Archer);
                let mut said: Vec<_> = face().map(ClientMessage::Face).into_iter().collect();
                said.push(shot);
                said
            }
            _ if near <= 1 => self.strike(face(), target, near),
            _ => (self.step(me, at, mob.position, true, (level, taken)))
                .into_iter()
                .collect(),
        }
    }

    /// Faces the mob and hits it, if it is beside it.
    fn strike(&self, face: Option<Heading>, target: Option<Id>, near: i64) -> Vec<ClientMessage> {
        if near > 1 {
            return Vec::new();
        }
        let mut said: Vec<_> = face.map(ClientMessage::Face).into_iter().collect();
        said.push(ClientMessage::UseAbility {
            ability: Ability::Attack,
            target,
        });
        said
    }

    /// One step nearer `goal` (or further from it), onto a free walkable
    /// cell, if any is better than standing.
    fn step(
        &mut self,
        me: &BotView,
        at: (i64, i64),
        goal: (i64, i64),
        nearer: bool,
        (level, taken): (&Level, &[(i64, i64)]),
    ) -> Option<ClientMessage> {
        let now = apart(at, goal);
        let cells = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (at.0 + dx, at.1 + dy)));
        let best = cells
            .filter(|&cell| cell != at && level.is_walkable(cell.0, cell.1))
            .filter(|cell| !taken.contains(cell))
            .map(|cell| (apart(cell, goal), cell))
            .filter(|&(then, _)| if nearer { then < now } else { then > now })
            .min_by_key(|&(then, cell)| {
                let along = (cell.0 - at.0).abs() + (cell.1 - at.1).abs();
                (if nearer { then } else { -then }, along)
            })?;
        self.steps += 1;
        Some(ClientMessage::Move {
            map: me.map,
            number: self.steps,
            to: Spot::middle_of(best.1),
        })
    }
}

/// How far apart two cells are, in steps.
pub(super) fn apart(a: (i64, i64), b: (i64, i64)) -> i64 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}
