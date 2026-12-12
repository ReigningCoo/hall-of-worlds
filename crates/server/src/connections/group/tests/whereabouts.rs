//! Mates told where each other are on the same map (`GroupNews::Where`).

use shared::group::GroupNews;
use shared::id::Id;
use shared::spot::Spot;
use shared::world::WorldId;

use super::Room;
use crate::connections::group::run;
use crate::connections::group::whereabouts::MOVE_TICKS;

/// Every `Where` client `n` was told since last asked.
fn wheres(room: &Room, n: usize) -> Vec<(Id, Option<Spot>)> {
    let news = room.news(n).into_iter();
    news.filter_map(|news| match news {
        GroupNews::Where { who, spot } => Some((who, spot)),
        _ => None,
    })
    .collect()
}

/// A tick at this number (moves are told every `MOVE_TICKS`).
fn tick_at(room: &mut Room, tick: u64) {
    let (clients, groups) = (&mut room.clients, &mut room.groups);
    run(clients, groups, tick, room.size, room.now);
}

fn on_world_map(room: &mut Room, n: usize, world: u128, at: (i64, i64)) {
    room.clients[n].world = Some(WorldId(uuid::Uuid::from_u128(world)));
    room.clients[n].character.world_position = at;
}

#[test]
fn mates_on_the_same_world_map_are_told_where_each_other_are() {
    let mut room = Room::new(6);
    on_world_map(&mut room, 0, 1, (10, 20));
    on_world_map(&mut room, 1, 1, (30, 40));
    on_world_map(&mut room, 2, 1, (50, 60));
    room.join(0, 1);
    let (brin, mara, odo) = (room.id(0), room.id(1), room.id(2));
    assert!(wheres(&room, 1).contains(&(brin, Some(Spot::new(10, 20)))));
    assert!(wheres(&room, 0).contains(&(mara, Some(Spot::new(30, 40)))));
    // Odo isn't in the group: nobody hears of him, nor he of them.
    assert!(wheres(&room, 2).is_empty());
    assert!(wheres(&room, 0).iter().all(|(who, _)| *who != odo));

    // A move waits for its turn, then is told once.
    room.clients[0].character.world_position = (11, 20);
    tick_at(&mut room, 1);
    assert!(wheres(&room, 1).is_empty());
    tick_at(&mut room, MOVE_TICKS);
    assert_eq!(wheres(&room, 1), vec![(brin, Some(Spot::new(11, 20)))]);
    tick_at(&mut room, MOVE_TICKS * 2);
    assert!(wheres(&room, 1).is_empty());

    // Another world: gone from the map at once.
    on_world_map(&mut room, 0, 2, (11, 20));
    tick_at(&mut room, MOVE_TICKS * 2 + 1);
    assert_eq!(wheres(&room, 1), vec![(brin, None)]);
    assert_eq!(wheres(&room, 0), vec![(mara, None)]);
}

#[test]
fn a_mate_leaving_or_logging_out_leaves_the_map() {
    let mut room = Room::new(6);
    for n in 0..3 {
        on_world_map(&mut room, n, 1, (n as i64, 0));
    }
    room.join(0, 1);
    room.join(0, 2);
    room.news(0);
    let (mara, odo) = (room.id(1), room.id(2));
    room.log_out(1);
    assert_eq!(wheres(&room, 0), vec![(mara, None)]);
    room.ask(2, shared::group::GroupAsk::Leave);
    assert_eq!(wheres(&room, 0), vec![(odo, None)]);
}
