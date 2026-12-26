//! A player casting a spell from their spellbook (magic plan PR 5), or a
//! design from the spell design panel: asked for with `SpellbookAsk::Cast`
//! or `CastDesign`, checked alike, wound up as the Magic ability (quicker
//! with Magic, `spell::cast_wind_up`), then its steps resolve once every
//! client has had its turn (`cast/run.rs`): the steps after a where on the
//! same tick, a missile's once its missiles land (`cast/flight.rs`), and a
//! where after an effect step `spell::step_millis` later.
//! A first step that hits nobody fizzles, costing only the time; otherwise
//! the Mana is paid all at once as it lands. Off levels (the world map, the
//! Hall) only a spell with no where is cast, on the caster alone.
//! Mobs cast by the same steps (`caster.rs`, `mobs.rs`).

mod at_item;
mod breath;
mod caster;
mod conditions;
mod creatures;
mod effects;
mod ending;
mod flight;
mod follow;
mod harm;
mod heal;
mod identify;
mod knock;
mod lasting;
mod mana;
mod mobs;
mod pay;
mod place;
mod resolve;
mod run;
pub(super) mod seen;
mod spread;
mod step;
mod told;

use bevy::prelude::*;
use shared::ability::Ability;
use shared::facing::Heading;
use shared::id::Id;
use shared::protocol::{CastNews, ServerMessage};
use shared::skill::SkillId;
use shared::spell::{CAST_COST, Spell, SpellKey, beats, cast_wind_up, spell_cost};
use shared::spot::Spot;
use shared::vitals::Vital;

use super::Client;
use super::action::Action;
use crate::ServerWorld;
use crate::combat::{Act, Pending, ticks_for};
use crate::storage::SiteId;

pub(super) use at_item::ask_cast_at_item;
pub(crate) use breath::breathe_out;
pub(crate) use mobs::MobCasts;
pub(crate) use mobs::start_mob_cast;
#[cfg(test)]
pub(super) use mobs::{NotCast, run_world_mob_casts};
pub(super) use run::run_casts;
#[cfg(test)]
pub(super) use run::run_due;

/// A player's spell: the one asked for, and the one whose steps are going on.
#[derive(Clone, Debug, Default)]
pub(crate) struct Casting {
    /// Asked for (`SpellbookAsk::Cast` or `CastDesign`), waiting to begin as
    /// the Magic ability.
    asked: Option<Asked>,
    /// Wound up, or landed with steps still to go.
    running: Option<Cast>,
    /// Missiles launched so far, numbering the next (`MissileId`).
    missiles: u32,
    /// The item `asked` goes at (`SpellbookAsk::CastAtItem`), if any.
    item: Option<Id>,
}

/// The spell asked for: one in the book by its key, or a design sent whole.
#[derive(Clone, Debug)]
pub(crate) enum Asked {
    Book(SpellKey),
    Design(Spell),
}

/// A spell under way.
#[derive(Clone, Debug)]
struct Cast {
    spell: Spell,
    /// The step to resolve next, at action tick `due`.
    next: usize,
    /// Which of that where step's merged wheres is next (0 the first).
    part: usize,
    /// What that where step's wheres so far have hit: the next step's
    /// targets once its last where is done.
    gathered: Vec<Aimed>,
    /// Where it was aimed (`run::aimed_at`), or the first thing it hit: which
    /// hits are kept when there are too many (`spread.rs`).
    centre: Option<Spot>,
    /// How many of that step's wheres and missiles clients were told of to
    /// draw.
    shown: usize,
    /// Mana given or drained back so far, in thousandths: never more in all
    /// than the spell cost (`mana.rs`).
    mana_back: u32,
    due: u64,
    /// The level it is cast on: it stops if the caster leaves. `None` off
    /// levels (the world map, the Hall), where only a spell with no where
    /// may be cast, landing on the caster alone.
    place: Option<(SiteId, u32)>,
    /// The caster's target, for the first where only.
    toward: Option<Id>,
    /// What the last where step hit (or, within a step, the where before):
    /// where the next where starts, and the effects' targets. Empty: the
    /// caster.
    aimed: Vec<Aimed>,
    /// The Form skills of the wheres so far, practised when an effect they
    /// carried does something.
    forms: Vec<SkillId>,
    /// A missile step's missiles still flying; the next step waits for them.
    flying: Vec<flight::Flying>,
    /// What that step's missiles have landed on so far.
    landed: Vec<Aimed>,
    /// Cast at this item (`at_item.rs`): its wheres are passed over, its
    /// Identify lands on the item alone and the rest on the caster.
    item: Option<Id>,
}

/// Something a where hit, kept between steps by id so it is followed if it
/// moves; a spot alone where it hit nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Aimed {
    creature: Option<Id>,
    at: Spot,
    height: i32,
    heading: Heading,
    /// Where the where that hit it started: what a vacuum pulls it towards.
    from: Start,
}

/// Where a where started: the creature it left from, followed if it moves,
/// or the spot alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Start {
    creature: Option<Id>,
    at: Spot,
}

/// `SpellbookAsk::Cast` or `CastDesign`: the spell kept for when it begins,
/// and Magic asked for like any ability, one at a time. Always stays.
pub(super) fn ask_cast(client: &mut Client, spell: Asked, target: Option<Id>) -> bool {
    if !(client.waiting.iter()).any(|a| matches!(a, Action::UseAbility { .. })) {
        client.casting.asked = Some(spell);
        client.casting.item = None;
        client.queue(Action::UseAbility {
            ability: Ability::Magic,
            target,
        });
    }
    true
}

/// Begins the spell asked for, if it is in the book (or sent whole), its
/// design allowed by the caster's skills, there is the Mana for it, nothing
/// else is under way, and (in The Way Inn) it stays on the caster. Whether the client is still there, and the cost.
pub(super) fn start_cast(
    client: &mut Client,
    world: &mut ServerWorld,
    target: Option<Id>,
) -> (bool, u32) {
    let tick = world.action_clock.ticks();
    let Some(asked) = client.casting.asked.take() else {
        debug!("Not casting: no spell asked for");
        return (true, 0);
    };
    let spell = match asked {
        Asked::Book(key) => (client.sheet.spellbook.by_key(key)).map(|kept| kept.spell.clone()),
        Asked::Design(spell) => Some(spell),
    };
    let Some(spell) = spell else {
        debug!("Not casting: the spell isn't in the book");
        return (true, 0);
    };
    let item = client.casting.item.take();
    let skills = Some(&client.sheet.skills);
    let limits = client.limits(tick);
    let mana = client.sheet.vitals.at(Vital::Mana, limits, tick);
    let refused = if client.casting.running.is_some() {
        Some("a spell is still under way")
    } else if shared::spell::check(&spell, skills).is_err() {
        Some("the design isn't allowed")
    } else if mana < spell_cost(&spell, skills) {
        Some("not enough Mana")
    } else if let Some(item) = item {
        at_item::refused(client, world, &spell, item)
    } else if spell.has_where() && crate::sites::in_inn(client) {
        Some("only on themselves in The Way Inn")
    } else {
        None
    };
    let place = client.visit.as_ref().map(|visit| visit.population());
    if place.is_none() && spell.has_where() && item.is_none() {
        debug!("Not casting: a where off levels");
        return (true, 0);
    }
    if let Some(why) = refused {
        debug!("Not casting: {why}");
        return (true, 0);
    }
    let me = client.entity_id();
    let at = client.visit.as_ref().map(|visit| visit.spot());
    if let (Some(place), Some(at)) = (place, at) {
        crate::entities::make_noise(world, place, shared::noise::Source::Spell, at);
    }
    let wind_up = cast_wind_up(Some(&client.sheet.skills));
    let lands_in = ticks_for(wind_up, client.speed);
    let beats = beats(&spell);
    client.fight.pending = Some(Pending {
        target: target.unwrap_or(me),
        act: Act::Cast,
        lands_at: tick + lands_in,
    });
    client.casting.running = Some(Cast {
        spell,
        next: 0,
        due: u64::MAX,
        place,
        toward: target,
        aimed: Vec::new(),
        forms: Vec::new(),
        flying: Vec::new(),
        landed: Vec::new(),
        part: 0,
        gathered: Vec::new(),
        centre: None,
        shown: 0,
        mana_back: 0,
        item,
    });
    let stayed = client.tell_started(&ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Magic,
        target: target.filter(|target| *target != me),
        lands_in: lands_in as u32,
        ready_in: ticks_for(CAST_COST, client.speed) as u32,
    });
    client.tell_cast(CastNews::Begun(beats));
    (stayed, CAST_COST)
}

/// The wind-up is over: the first step resolves once every client has had
/// its turn (`run_casts`). Always stays.
pub(super) fn land_cast(client: &mut Client, world: &ServerWorld) -> bool {
    if let Some(cast) = client.casting.running.as_mut() {
        cast.due = world.action_clock.ticks();
    }
    true
}

/// Ends whatever `client` is casting or was about to, telling them if a spell
/// had begun: they have died.
pub(super) fn stop(client: &mut Client) {
    (client.casting.asked, client.casting.item) = (None, None);
    if client.casting.running.take().is_some() {
        client.link.send(&ServerMessage::CastEnded);
        client.tell_cast(CastNews::Over);
    }
}

/// A wind-up called off: a spell's goes with it.
pub(super) fn call_off(client: &mut Client, act: Act) {
    if matches!(act, Act::Cast) && client.casting.running.take().is_some() {
        client.tell_cast(CastNews::Over);
    }
}
