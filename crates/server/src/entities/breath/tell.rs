//! Telling players of breaths being drawn by creatures they see: as each
//! begins, or when whoever draws it comes into sight (so nobody comes round a
//! corner into one unwarned), again when it is put off, and when it is over.

use shared::breath::BreathKind;
use shared::energy::ACTION_TICKS_PER_SECOND;
use shared::id::Id;
use shared::protocol::{BreathNews, ServerMessage};

use crate::ServerWorld;
use crate::connections::Client;

/// A breath being drawn: whose, what, from which mouth, and the action tick it
/// comes out at.
#[derive(Clone, Copy, Debug)]
pub(in crate::entities) struct Drawn {
    who: Id,
    kind: BreathKind,
    mouth: u8,
    lands_at: u64,
}

/// Every breath being drawn in `world`.
pub(in crate::entities) fn being_drawn(world: &ServerWorld) -> Vec<Drawn> {
    let mobs = world.populations.0.values().flat_map(|here| &here.mobs);
    mobs.filter_map(|mob| {
        let (kind, mouth, lands_at) = mob.breathing()?;
        Some(Drawn {
            who: mob.id,
            kind,
            mouth,
            lands_at,
        })
    })
    .collect()
}

/// Tells a client what is new to it of the breaths being `drawn` by those it
/// sees at `tick`.
pub(in crate::entities) fn tell_breaths(client: &mut Client, drawn: &[Drawn], tick: u64) {
    for one in drawn {
        if !client.seen_entities.contains_key(&one.who)
            || client.seen_breaths.get(&one.who) == Some(&one.lands_at)
        {
            continue;
        }
        client.seen_breaths.insert(one.who, one.lands_at);
        let left = one.lands_at.saturating_sub(tick);
        let news = BreathNews::Begun {
            who: one.who,
            mouth: one.mouth,
            kind: one.kind,
            millis: (left * 1000 / ACTION_TICKS_PER_SECOND as u64) as u32,
        };
        client.link.send(&ServerMessage::Breath(news));
    }
    if client.seen_breaths.is_empty() {
        return;
    }
    let mut over = Vec::new();
    client.seen_breaths.retain(|&who, _| {
        let still = drawn.iter().any(|one| one.who == who);
        if !still {
            over.push(who);
        }
        still
    });
    for who in over {
        let news = ServerMessage::Breath(BreathNews::Over(who));
        client.link.send(&news);
    }
}
