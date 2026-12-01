//! Making patrons: every playable kind alike, looks and gender rolled as
//! mobs', in plain clothes; and filling an instance's tables as it opens.

use shared::creature::CreatureKind;
use shared::door::Side;
use shared::facing::Heading;
use shared::gender::Gender;
use shared::inn::{self, Seat};
use shared::item::{ItemKind, Quality};
use shared::rng::Seed;

use super::{Folk, InnRole, SECOND};
use crate::ServerWorld;
use crate::entities::{INN_NUMBERS, Mob, inn_mob};
use crate::storage::SiteId;

/// Patrons to every 10 seats (owner, 2026-11-30).
const PER_TEN_SEATS: usize = 7;

const KIND: i64 = 1;
const CLOTHES: i64 = 2;
const TABLES: i64 = 3;
pub(super) const TALK: i64 = 4;
pub(super) const MOVE: i64 = 5;
pub(super) const COMING: i64 = 6;

/// Fills a newly opened instance's ground floor: its folk, patrons at whole
/// tables in a rolled order, `PER_TEN_SEATS` to every 10 seats, each on
/// their seat facing its table, the staff at their places and the innkeeper
/// just inside the archway. Other levels have none.
pub(crate) fn populate_folk(world: &mut ServerWorld, place: (SiteId, u32)) {
    let (SiteId::InnInstance(number), inn::GROUND) = place else {
        return;
    };
    let tick = world.action_clock.ticks();
    let seed = Seed::new(world.seed.value()).derive("inn folk");
    let mut folk = Folk::new(Seed::new(seed.at(&[i64::from(number)])), tick);
    let mut tables: Vec<usize> = (0..folk.next_talk.len()).collect();
    tables.sort_by_key(|&table| folk.roll(TABLES, table as u64));
    let mut patrons = Vec::new();
    for table in tables {
        let seats: Vec<usize> = (0..folk.seats.len())
            .filter(|&seat| folk.seats[seat].table == table)
            .collect();
        for seat in seats {
            if patrons.len() == folk.target {
                break;
            }
            let at = folk.seats[seat];
            let mut patron = make_patron(world, &mut folk, at.at);
            if !folk.may_sit(seat, patron.kind) {
                continue;
            }
            sit(&mut patron, &at, seat);
            patrons.push(patron);
        }
    }
    let staff = folk.hire(world);
    let keeper = super::garrick::garrick(world, inn::spots::START);
    folk.keeper = Some(super::keeper::Keeper::new(keeper.id));
    let Some(population) = world.populations.0.get_mut(&place) else {
        return;
    };
    for mob in patrons.into_iter().chain(staff).chain([keeper]) {
        population.add_mob(mob, tick);
    }
    world.populations.3.0.insert(place, folk);
}

impl Folk {
    fn new(seed: Seed, tick: u64) -> Self {
        let seats = inn::seats();
        let tables = seats.iter().map(|seat| seat.table + 1).max().unwrap_or(0);
        let mut folk = Folk {
            seed,
            target: seats.len() * PER_TEN_SEATS / 10,
            behind_door: behind_door(&seats),
            seats,
            next_talk: Vec::new(),
            next_move: 0,
            next_coming: 0,
            made: 0,
            upstairs: Vec::new(),
            posts: inn::staff_posts(),
            staff: Vec::new(),
            served: vec![None; tables],
            tidy: super::cleaner::Tidying {
                version: tick,
                next_up: tick + super::cleaner::UP_EVERY.0 * SECOND,
                ..Default::default()
            },
            keeper: None,
        };
        folk.next_talk = (0..tables as u64)
            .map(|table| tick + folk.roll(TALK, table) % (8 * SECOND))
            .collect();
        folk.next_move = folk.after(MOVE, tick, super::comings::MOVE_EVERY);
        folk.next_coming = folk.after(COMING, tick, super::comings::COMING_EVERY);
        folk
    }
}

/// Which seats are behind a door: those in private rooms.
fn behind_door(seats: &[Seat]) -> Vec<bool> {
    let rooms = inn::rooms(inn::GROUND);
    (seats.iter())
        .map(|seat| {
            let (x, y) = seat.at;
            (rooms.iter())
                .any(|room| room.kind == inn::RoomKind::PrivateRoom && room.contains(x, y))
        })
        .collect()
}

/// A new patron at `at`, of a kind rolled evenly from the playable ones.
pub(super) fn make_patron(world: &ServerWorld, folk: &mut Folk, at: (i64, i64)) -> Mob {
    let number = INN_NUMBERS + folk.made;
    folk.made += 1;
    let kinds: Vec<CreatureKind> = (CreatureKind::ALL.into_iter())
        .filter(|kind| kind.def().playable)
        .collect();
    let roll = folk.roll(KIND, u64::from(number));
    let kind = kinds[(roll % kinds.len() as u64) as usize];
    let mut spawn = shared::mob::spawn_at(folk.seed, kind, number, at);
    spawn.gear = plain_clothes(folk.roll(CLOTHES, u64::from(number)), spawn.gender);
    spawn.coins = 0;
    inn_mob(world, &spawn, InnRole::to_seat(0))
}

/// Puts a patron on seat number `index`, facing its table.
pub(super) fn sit(patron: &mut Mob, seat: &Seat, index: usize) {
    patron.put(seat.at);
    patron.heading = facing(seat.facing);
    patron.inn = Some(InnRole::Patron {
        aim: super::Aim::Seat(index),
        seated: true,
    });
}

/// The heading of a side.
pub(super) fn facing(side: Side) -> Heading {
    let (x, y) = side.beside((0, 0));
    Heading::of(x, y).unwrap_or_default()
}

/// A shirt, trousers or a skirt, a tunic and shoes; sometimes a belt or a
/// hat. Never armour or weapons. Common, as rolled where it is made.
fn plain_clothes(roll: u64, gender: Gender) -> Vec<(ItemKind, Option<Quality>)> {
    let percent = |what: u64| (roll / 100u64.pow(what as u32)) % 100;
    let skirt = match gender {
        Gender::Female => percent(0) < 60,
        _ => percent(0) < 5,
    };
    let mut gear = vec![
        (ItemKind::Shirt, None),
        (
            if skirt {
                ItemKind::Skirt
            } else {
                ItemKind::Trousers
            },
            None,
        ),
        (ItemKind::Tunic, None),
        (ItemKind::Shoes, None),
    ];
    if percent(1) < 40 {
        gear.push((ItemKind::Belt, None));
    }
    if percent(2) < 20 {
        gear.push((ItemKind::Hat, None));
    }
    gear
}
