//! Mobs and doors: a mob with hands finds its way through closed doors and
//! opens them as it comes to them; one without hands is stopped by them, but
//! a slime passes under them (`mob::kind_footing`), leaving them shut. The
//! inn's folk close them behind them (`close_behind`). Only
//! on site levels for now: in the wilderness, a cutout's closed door is a wall
//! to every mob.

use shared::body::has_hands;
use shared::door::{Side, Swing};
use shared::dungeon::{Cell, Level};
use shared::noise::Source;
use shared::poi::Poi;
use shared::spot::Spot;

use super::{Mob, Population};
use crate::ServerWorld;
use crate::connections::Client;

/// What a site level's mobs need to open doors.
#[derive(Debug)]
pub(crate) struct MobDoors {
    /// The poi the site is behind, to know how its doors started.
    pub(crate) poi: Poi,
    /// The level with every door open, for those with hands to find their
    /// way by.
    pub(crate) open: Level,
}

/// A door a mob opened: where, and how it hangs now.
pub(crate) struct Opened {
    pub(crate) place: (crate::storage::SiteId, u32),
    pub(crate) poi: Poi,
    pub(crate) at: (i64, i64),
    pub(crate) swing: Swing,
    /// The mob that opened it, if it knows nothing of the level's traps (not
    /// one of its denizens): its door traps catch it (traps plan PR 9).
    pub(crate) stranger: Option<shared::id::Id>,
}

impl Population {
    /// Its level, as its mobs know it.
    pub(crate) fn level(&self) -> &Level {
        &self.level
    }

    /// The shape of its ground, `None` where flat.
    pub(crate) fn relief(&self) -> Option<&shared::relief::Relief> {
        self.relief.as_ref()
    }

    /// A door on its level has changed. Its mobs know which are locked: they
    /// live there.
    pub(crate) fn set_door(&mut self, (x, y): (i64, i64), door: shared::door::Door) {
        self.level.set_swing(x, y, door.swing);
        self.level.set_locked(x, y, door.is_locked());
        if let Some(doors) = &mut self.doors {
            doors.open = self.level.with_doors_open();
        }
    }

    /// Developer tools: a piece of furniture was put on its level by hand
    /// (`sites::share_furniture`), replacing any it overlaps, so its mobs'
    /// moves cost what players' do.
    pub(crate) fn place_furniture(&mut self, piece: shared::furniture::Piece) {
        self.level.place_furniture(piece);
        if let Some(doors) = &mut self.doors {
            doors.open.place_furniture(piece);
        }
    }

    /// A tree on its level was felled or has grown (`sites::share_trees`), so
    /// its mobs walk round or through it as players do.
    pub(crate) fn set_felled(&mut self, (x, y): (i64, i64), stage: shared::tree::TreeStage) {
        self.level.set_felled(x, y, Some(stage));
        if let Some(doors) = &mut self.doors {
            doors.open.set_felled(x, y, Some(stage));
        }
    }
}

/// The level a mob finds its way by: one with hands goes as if every door were
/// open, and opens them as it comes to them (`open_on_the_way`).
pub(super) fn way_level<'a>(mob: &Mob, level: &'a Level, doors: Option<&'a MobDoors>) -> &'a Level {
    match doors {
        Some(doors) if has_hands(mob.kind) => &doors.open,
        _ => level,
    }
}

/// A mob that has just stepped into a closed door (`way_level`) opens it
/// instead, staying where it was (`was_at`): away from it, or towards it for
/// a secret door. Where the door is and how it hangs now.
pub(super) fn open_on_the_way(
    mob: &mut Mob,
    level: &mut Level,
    was_at: Spot,
) -> Option<((i64, i64), Swing)> {
    let (x, y) = mob.position;
    if !level.is_shut(x, y) {
        return None;
    }
    mob.place(was_at);
    let was_at = was_at.cell();
    let runs = level.opening_runs_east_west(x, y);
    let from = Side::of(runs, (x, y), was_at);
    let side = if level.cell(x, y) == Cell::SecretDoor {
        from
    } else {
        from.opposite()
    };
    let swing = Swing::Open(side);
    level.set_swing(x, y, swing);
    Some(((x, y), swing))
}

/// After a mob's step from `was` (`run_mobs`): one with hands that came to a
/// closed door opens it instead (a gate's other leaf with it), noted in
/// `opened`.
pub(super) fn open_doors(
    mob: &mut Mob,
    level: &mut Level,
    doors: &mut Option<MobDoors>,
    (was, place): (Spot, (crate::storage::SiteId, u32)),
    opened: &mut Vec<Opened>,
) {
    // A slime under a closed door leaves it as it is (`mob::kind_footing`).
    let Some(doors) = doors.as_mut().filter(|_| has_hands(mob.kind)) else {
        return;
    };
    let Some((at, swing)) = open_on_the_way(mob, level, was) else {
        return;
    };
    let poi = doors.poi;
    let other = shared::door::gate_partner(level, at.0, at.1);
    let other = other.filter(|&(x, y)| level.is_shut(x, y));
    for at in std::iter::once(at).chain(other) {
        level.set_swing(at.0, at.1, swing);
        opened.push(Opened {
            place,
            poi,
            at,
            swing,
            stranger: (!mob.is_denizen()).then_some(mob.id),
        });
    }
    doors.open = level.with_doors_open();
}

/// The inn's folk close a door behind them once through it (`was_at`, the
/// cell they stepped off), unless someone is standing in it (`taken`, as it
/// is after the step). Other mobs leave doors as they are.
pub(super) fn close_behind(
    mob: &Mob,
    level: &mut Level,
    doors: Option<&MobDoors>,
    (was_at, place): ((i64, i64), (crate::storage::SiteId, u32)),
    (taken, opened): (&super::Taken, &mut Vec<Opened>),
) {
    let (x, y) = was_at;
    let through = mob.inn.is_some() && mob.position != was_at && !taken.contains(&was_at);
    let open = matches!(level.swing(x, y), Some(Swing::Open(_)));
    let (Some(doors), true, true) = (doors, through, open) else {
        return;
    };
    if level.cell(x, y) != Cell::Door {
        return;
    }
    level.set_swing(x, y, Swing::Closed);
    opened.push(Opened {
        place,
        poi: doors.poi,
        at: was_at,
        swing: Swing::Closed,
        stranger: None,
    });
}

/// Mobs opening doors are heard next tick.
pub(super) fn heard_opening(world: &mut ServerWorld, opened: &[Opened]) {
    for door in opened {
        super::make_noise(world, door.place, Source::Door, Spot::middle_of(door.at));
    }
}

/// Doors mobs opened stand open for everyone, setting off any trap on them.
pub(super) fn swing_open(clients: &mut [Client], world: &mut ServerWorld, opened: Vec<Opened>) {
    for door in opened {
        // A stranger opening a trapped door sets it off (traps plan PR 9).
        let stranger = door.stranger.map(|mob| (door.place, door.at, mob));
        crate::sites::mob_opened(world, door);
        if let Some(opened) = stranger {
            crate::sites::traps::opened_by_mob(world, clients, opened);
        }
    }
}
