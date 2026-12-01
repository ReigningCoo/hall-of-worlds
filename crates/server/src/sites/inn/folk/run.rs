//! Minding the inn's folk each tick, before the mobs run (`entities`'
//! `mind_inn_folk`): those who have got where they were going sit down,
//! leave or go upstairs; then talking, moving, coming and going, and the
//! staff's work (cleaners clearing what they reach).

use shared::door::Swing;
use shared::inn;
use shared::inn::spots::{ENTRANCE, STAIRS};

use super::comings::send;
use super::patron::facing;
use super::{Aim, Folk, InnRole};
use crate::ServerWorld;
use crate::entities::{Doing, Opened, Population};
use crate::storage::SiteId;

/// A player on a level, and their cell.
pub(crate) type Standing = ((SiteId, u32), (i64, i64));

/// Minds every level's folk; `standing` is where each player is. The folk
/// of a level no longer in use go with it.
pub(crate) fn run_folk(world: &mut ServerWorld, standing: &[Standing], tick: u64) {
    let places: Vec<(SiteId, u32)> = world.populations.3.0.keys().copied().collect();
    for place in places {
        let Some(mut folk) = world.populations.3.0.remove(&place) else {
            continue;
        };
        if !world.populations.0.contains_key(&place) {
            continue;
        }
        let here: Vec<(i64, i64)> = (standing.iter())
            .filter(|(at, _)| *at == place)
            .map(|&(_, cell)| cell)
            .collect();
        folk.find_bags(world, place);
        folk.tidy.players_up =
            (standing.iter()).any(|&((site, floor), _)| site == place.0 && floor == inn::UPSTAIRS);
        let coming = folk.coming(world, place, &here, tick);
        let mut opened = Vec::new();
        if let Some(population) = world.populations.0.get_mut(&place) {
            folk.settle((population, place), &here, tick, &mut opened);
            folk.come_back(population, &here, tick);
            folk.talk(population, tick);
            folk.move_one(population, &here, tick);
            folk.come_down(population, &here, tick);
            folk.work(population, &here, tick);
            folk.keep(population, tick);
            if let Some(coming) = coming {
                folk.come_or_go((population, place), coming, tick, &mut opened);
            }
        }
        folk.take_cleared(world, place);
        for door in opened {
            crate::sites::mob_opened(world, door);
        }
        world.populations.3.0.insert(place, folk);
    }
}

impl Folk {
    /// Patrons at rest where they were going: on their seat they sit, facing
    /// its table; at the entrance they are gone (the door shut behind them);
    /// on the stairs they go up. Anywhere else (stuck, or their seat taken by
    /// a player) they set off again, to another seat if theirs is taken.
    fn settle(
        &mut self,
        (population, place): (&mut Population, (SiteId, u32)),
        standing: &[(i64, i64)],
        tick: u64,
        opened: &mut Vec<Opened>,
    ) {
        let resting: Vec<_> = (population.mobs.iter())
            .filter(|mob| mob.doing == Doing::Idle)
            .filter_map(|mob| Some((mob.id, mob.inn?, mob.position)))
            .collect();
        for (id, role, at) in resting {
            let InnRole::Patron { aim, seated } = role else {
                continue;
            };
            let index = population.mobs.iter().position(|mob| mob.id == id);
            let Some(index) = index else {
                continue;
            };
            match aim {
                Aim::Seat(_) if seated => {}
                Aim::Seat(seat) if at == self.seats[seat].at => {
                    let mob = &mut population.mobs[index];
                    mob.heading = facing(self.seats[seat].facing);
                    mob.inn = Some(InnRole::Patron { aim, seated: true });
                }
                Aim::Seat(seat) => {
                    let free = self.free_seats(&population.mobs, standing);
                    let mut to = seat;
                    if standing.contains(&self.seats[seat].at) {
                        let kind = population.mobs[index].kind;
                        match self.pick_seat(&free, (11, tick), None, kind) {
                            Some(other) => to = other,
                            None => continue,
                        }
                    }
                    send(population, index, Aim::Seat(to), self.seats[to].at, tick);
                }
                Aim::Out if at == ENTRANCE => {
                    population.take_mob(id);
                    if !standing.contains(&ENTRANCE) {
                        opened.extend(population.swing_door(place, ENTRANCE, Swing::Closed));
                    }
                }
                Aim::Upstairs if at == STAIRS => self.gone_up(population, id, tick),
                Aim::Out => send(population, index, aim, ENTRANCE, tick),
                Aim::Upstairs => send(population, index, aim, STAIRS, tick),
            }
        }
    }
}
