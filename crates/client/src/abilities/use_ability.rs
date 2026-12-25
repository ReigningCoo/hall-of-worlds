//! Using abilities: from a slot pressed (a click, a tap or its key), or by
//! themselves when automatic, whenever they can be done; and keeping the
//! server's timing of the player's own.

use bevy::prelude::*;
use shared::ability::{Ability, BAR_SLOTS, BarThing};
use shared::combat::{Body, CANCEL_PENALTY, Weapon, Wielded, in_reach};
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::sheet::Feeling;

use super::approach::weapon_reach;
use super::defend;
use super::manual::Manual;
use super::own_bar::OwnBar;
use super::spells::{Standing, ask_cast, auto_aim, can_cast, spell_of};
use crate::character::{CharacterSheet, WithBonuses};
use crate::common::{
    CurrentDungeon, DrawnGround, Facing, Flies, GameView, Other, OwnAbility, OwnVitals, PlayerSize,
    PlayerSpeed, ServerTick, SpotPosition, Target, WorkEnergy,
};
use crate::connection::{FromServer, ToServer};
use crate::inventory::Carried;
use crate::player::{Player, PlayerMoving};

/// How long an ask is waited on before asking again, in seconds: the server
/// answers at once if it does at all.
pub(super) const ASK_WAIT: f64 = 1.0;

/// A slot on the action bar was used.
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct UseSlot(pub u8);

/// An ability on the Abilities page, or a spell on the Spells page, was
/// clicked or tapped: used as from a slot.
#[derive(Message, Clone, Copy, Debug)]
pub(super) struct UseListed(pub BarThing);

/// What the server says of the player's ability: when it lands, and when they
/// can act again.
pub(super) fn take_timing(
    mut from_server: MessageReader<FromServer>,
    time: Res<Time>,
    speed: Res<PlayerSpeed>,
    mut own: ResMut<OwnAbility>,
    mut manual: ResMut<Manual>,
    mut work: MessageWriter<WorkEnergy>,
) {
    let now = time.elapsed_secs_f64();
    let seconds = |ticks: u32| f64::from(ticks) / ACTION_TICKS_PER_SECOND;
    for FromServer(message) in from_server.read() {
        match message {
            ServerMessage::AbilityStarted {
                who: None,
                ability,
                lands_in,
                ready_in,
                ..
            } => {
                // Steps wait for it here as on the server, and a journey stops.
                work.write(WorkEnergy::Begun(ready_in.saturating_mul(speed.0)));
                *own = OwnAbility {
                    started: now,
                    lands: now + seconds(*lands_in),
                    ready: now + seconds(*ready_in),
                    asked_until: 0.0,
                    begun: Some(*ability),
                    casting: own.casting || *ability == Ability::Magic,
                };
                manual.begun(*ability, own.lands);
            }
            ServerMessage::AbilityLanded {
                who: None,
                landed: Landed::Cancelled,
                ..
            } => {
                // By harm, Stop or a tool put away too: they can walk again.
                // Called off here already (`cancel.rs`), this changes nothing.
                work.write(WorkEnergy::CalledOff {
                    penalty: CANCEL_PENALTY,
                });
                let penalty = f64::from(CANCEL_PENALTY) / f64::from(speed.0.max(1));
                if own.begun == Some(Ability::Magic) {
                    own.casting = false;
                }
                own.lands = now;
                own.ready = now + penalty / ACTION_TICKS_PER_SECOND;
                manual.lands = now;
            }
            ServerMessage::CastEnded => own.casting = false,
            // Gone with whoever was at it.
            ServerMessage::Welcome { .. } => {
                *own = OwnAbility::default();
                manual.lands = now;
            }
            // Nothing is under way or owed any more, as on the server.
            ServerMessage::Killed { .. } => {
                own.casting = false;
                (own.lands, own.ready, manual.lands) = (now, now, now);
                work.write(WorkEnergy::Forgiven);
            }
            _ => {}
        }
    }
}

/// Asks the server for an ability at the target (`None`: the player).
pub(super) fn ask(
    ability: Ability,
    target: Option<shared::id::Id>,
    now: f64,
    own: &mut OwnAbility,
    to_server: &mut MessageWriter<ToServer>,
) {
    own.asked_until = now + ASK_WAIT;
    to_server.write(ToServer(ClientMessage::UseAbility { ability, target }));
}

/// Where the player stands and which way they face.
type PlayerAt<'w, 's> = Single<'w, 's, (&'static SpotPosition, &'static Facing), With<Player>>;

/// Automatic abilities and spells, done whenever they can be, taking turns in
/// the bar's order: the first whose time has come is asked for (owner,
/// 2026-11-07). Attack (and Bash) with an enemy targeted, in sight and in reach; Ranged
/// Attack with one in sight and in range with no wall between; Defend,
/// recharged, with one within two cells (`defend.rs`); a
/// spell by its effects (`spells::auto_aim`: a heal on the player at a
/// quarter of their Health, a harmful one when its first step would hit the
/// enemy targeted), with the Mana. Never while the player is moving or
/// something they chose by hand is waiting or winding up: those come first.
#[allow(clippy::too_many_arguments)]
pub(super) fn use_automatic(
    view: Res<State<GameView>>,
    bar: Res<OwnBar>,
    (carried, sheet, bonused): (Res<Carried>, Res<CharacterSheet>, Res<WithBonuses>),
    target: Res<Target>,
    (dungeon, ground): (Res<CurrentDungeon>, Res<DrawnGround>),
    (time, vitals, clock): (Res<Time>, Res<OwnVitals>, Res<ServerTick>),
    (player, size): (PlayerAt, Res<PlayerSize>),
    others: Query<(&Other, &SpotPosition, Option<&Flies>)>,
    (moving, manual, peace): (Res<PlayerMoving>, Res<Manual>, Res<super::peace::Peace>),
    mut own: ResMut<OwnAbility>,
    mut to_server: MessageWriter<ToServer>,
) {
    let now = time.elapsed_secs_f64();
    if *view.get() != GameView::Dungeon
        || own.is_busy(now)
        || moving.is_moving()
        || manual.holds(now)
    {
        return;
    }
    let relief = ground.relief.as_ref();
    let (at, facing) = *player;
    let me = Body::on(relief, at.0, size.0);
    let enemy = target.0.and_then(|id| {
        others
            .iter()
            .find(|(other, ..)| other.id == id && other.feeling == Feeling::Unfriendly)
            .map(|(other, at, flies)| {
                let flight = flies.map(|flies| flies.0);
                let swims = shared::swim::swims(other.kind);
                let body = Body::on(relief, at.0, other.size).flying(flight);
                (other.id, body.swimming(swims))
            })
    });
    let standing = Standing {
        level: &dungeon.level,
        me,
        heading: facing.0,
        enemy,
    };
    let automatic = (bar.0.slots[..BAR_SLOTS].iter().flatten())
        .filter(|slot| slot.auto)
        .map(|slot| slot.thing);
    for thing in automatic {
        match thing {
            // Bash (shields plan PR 7) as Attack, by a fist's reach.
            BarThing::Ability(ability @ (Ability::Attack | Ability::Bash))
                if ability.can_use(&carried.0, &sheet.0) && !peace.refuses(ability) =>
            {
                let reach = match ability {
                    Ability::Bash => Weapon::UNARMED.reach(),
                    _ => weapon_reach(&Wielded::of(&carried.0)),
                };
                let reached = enemy.filter(|(_, them)| in_reach(&dungeon.level, &me, reach, them));
                if let Some((id, _)) = reached {
                    ask(ability, Some(id), now, &mut own, &mut to_server);
                    return;
                }
            }
            BarThing::Ability(Ability::RangedAttack)
                if Ability::RangedAttack.can_use(&carried.0, &sheet.0)
                    && !peace.refuses(Ability::RangedAttack) =>
            {
                let strength = (bonused.0.as_ref()).unwrap_or(&sheet.0.attributes).strength;
                let shooting = (&carried.0, strength);
                let reached = enemy.filter(|(_, them)| {
                    super::shoot::in_range(&dungeon.level, shooting, &me, them)
                });
                if let Some((id, _)) = reached {
                    ask(
                        Ability::RangedAttack,
                        Some(id),
                        now,
                        &mut own,
                        &mut to_server,
                    );
                    return;
                }
            }
            BarThing::Ability(Ability::Defend)
                if Ability::Defend.can_use(&carried.0, &sheet.0)
                    && defend::recharged(&sheet.0, &clock, now) =>
            {
                let near = enemy.is_some_and(|(_, them)| defend::near(&dungeon.level, &me, &them));
                if near {
                    ask(Ability::Defend, None, now, &mut own, &mut to_server);
                    return;
                }
            }
            // Passed over while the last one is going.
            BarThing::Spell(key)
                if !own.casting && can_cast(key, &sheet.0, (&vitals, now), peace.0) =>
            {
                let aimed = spell_of(key, &sheet.0)
                    .and_then(|spell| auto_aim(spell, (&vitals, now), &standing));
                if let Some(at) = aimed {
                    ask_cast(key, at, now, &mut own, &mut to_server);
                    return;
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests;
