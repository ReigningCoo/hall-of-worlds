//! Telling each player the blood near them on their level.

use shared::blood::BloodSpot;
use shared::protocol::ServerMessage;
use shared::spot::{CELL_SPAN, Spot};

use crate::ServerWorld;
use crate::connections::{Client, Phase};
use crate::storage::SiteId;

/// How far from the player spots are told, in cells (the wilderness goes on
/// for ever; a site is all told).
const REACH: i64 = 64;

/// Moving this far (cells) from where they were last told tells them again.
const RETELL_AFTER: i64 = 16;

/// A level, its blood's version, and the cell the player stood in.
type Told = ((SiteId, u32), u64, (i64, i64));

/// What a player was last told of blood. `None` off levels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BloodTold(Option<Told>);

impl BloodTold {
    /// Whether a player now on `level` (at `version`, standing in `cell`)
    /// needs telling again.
    fn stale(&self, level: (SiteId, u32), version: u64, cell: (i64, i64)) -> bool {
        match self.0 {
            Some((told, told_version, at)) => {
                told != level
                    || told_version != version
                    || (at.0 - cell.0).abs().max((at.1 - cell.1).abs()) > RETELL_AFTER
            }
            None => true,
        }
    }
}

/// Every tick: lets faded blood go, and tells each player on a level the
/// spots near them whenever they changed, the player arrived or moved on far.
pub(crate) fn sync(clients: &mut [Client], world: &mut ServerWorld) {
    let now = world.action_clock.ticks();
    world.blood.age(now);
    for client in clients {
        if client.phase != Phase::Playing {
            continue;
        }
        let Some(visit) = client.visit.as_ref() else {
            client.ground_told.blood = BloodTold::default();
            continue;
        };
        let level = (visit.id(), visit.index());
        let me = visit.spot();
        let (spots, version) = world.blood.on(level);
        if !client.ground_told.blood.stale(level, version, me.cell()) {
            continue;
        }
        let near: Vec<BloodSpot> = spots.iter().copied().filter(|s| near(s.at, me)).collect();
        client.link.send(&ServerMessage::Blood(near));
        client.ground_told.blood = BloodTold(Some((level, version, me.cell())));
    }
}

/// Whether a spot at `at` is within `REACH` of the player at `me`.
fn near(at: Spot, me: Spot) -> bool {
    let span = REACH * CELL_SPAN;
    (at.x - me.x).abs() <= span && (at.y - me.y).abs() <= span
}
