//! Hiring from a town board (companions plan PR 10): the first wage paid,
//! the hireling theirs at the pay agreed and of its quality, gone from the
//! board for everyone; refused with nothing changed when too dear, gone or
//! over the limits.

use shared::companion::{CompanionKind, CompanionRefusal, Hire, Hireling};
use shared::poi::{CHUNK_SIZE, ChunkPos};

use super::take_on;
use crate::connections::tests::TestClient;

const SIZE: u8 = shared::group::DEFAULT_GROUP_SIZE;

/// The world-time day a new world starts on.
const TODAY: u64 = 0;

/// A town near the start with a board of three or more, its building and
/// today's board.
fn a_board(test: &mut TestClient) -> (ChunkPos, u16, Vec<Hireling>) {
    let (x, y) = test.client.world_position();
    let reach = 12 * CHUNK_SIZE;
    let pois = test
        .world
        .pois
        .in_area((x - reach, y - reach), (x + reach, y + reach));
    let mut towns: Vec<ChunkPos> = (pois.into_iter())
        .filter(|poi| poi.kind.is_town())
        .map(|poi| poi.chunk)
        .collect();
    towns.sort_unstable();
    for town in towns {
        for building in 0..200 {
            let board = crate::quests::board_today(&mut test.world, town, building);
            if let Some(board) = board.filter(|board| board.hirelings.len() >= 4) {
                assert_eq!(board.day, TODAY);
                return (town, building, board.hirelings);
            }
        }
    }
    panic!("no town near the start with an Inn or Tavern");
}

/// A test client carrying 10 gold, enough for any wage.
fn with_coins() -> TestClient {
    let mut test = TestClient::new();
    let limits = test.world.stacks;
    (test.client.inventory)
        .receive_coins(100_000, limits, None, &mut crate::ids::new_id)
        .unwrap();
    test
}

fn hire(town: ChunkPos, building: u16, slot: u8, share: u8) -> Hire {
    Hire {
        town,
        building,
        day: TODAY,
        slot,
        share,
    }
}

#[test]
fn hiring_pays_the_first_wage_and_takes_them_off_the_board() {
    let mut test = with_coins();
    let (town, building, board) = a_board(&mut test);
    let wanted = board[0].clone();
    let before = test.client.inventory.coins_carried();
    let asked = hire(town, building, wanted.slot, 25);
    let who = take_on(&mut test.client, &mut test.world, asked, SIZE).expect("hired");
    let pay = wanted.pay(25);
    assert_eq!(
        test.client.inventory.coins_carried(),
        before - u64::from(pay.wage)
    );
    let kept = test.client.companions.kept.iter();
    let save = &kept
        .map(|k| &k.save)
        .find(|s| s.companion.id == who)
        .unwrap();
    assert_eq!(save.companion.kind, CompanionKind::Hireling);
    assert_eq!(save.companion.pay, pay);
    assert_eq!(save.companion.name, wanted.given);
    assert_eq!((save.creature, save.seed), (wanted.kind, wanted.seed));
    assert_eq!(save.quality, wanted.quality);
    assert_eq!(save.gender, wanted.gender);
    // Gone for everyone today.
    let now = crate::quests::board_today(&mut test.world, town, building).unwrap();
    assert!(now.hirelings.iter().all(|h| h.slot != wanted.slot));
    let again = take_on(&mut test.client, &mut test.world, asked, SIZE);
    assert_eq!(again, Err(CompanionRefusal::HirelingGone));
}

#[test]
fn too_dear_changes_nothing() {
    let mut test = with_coins();
    let (town, building, board) = a_board(&mut test);
    test.client
        .inventory
        .items
        .retain(|placed| placed.item.kind.coin_value().is_none());
    let asked = hire(town, building, board[0].slot, 0);
    let refused = take_on(&mut test.client, &mut test.world, asked, SIZE);
    let wage = board[0].pay(0).wage;
    assert_eq!(refused, Err(CompanionRefusal::TooDear { wage }));
    assert!(test.client.companions.kept.is_empty());
    let now = crate::quests::board_today(&mut test.world, town, building).unwrap();
    assert_eq!(now.hirelings.len(), board.len());
}

#[test]
fn only_offered_shares_and_slots() {
    let mut test = with_coins();
    let (town, building, board) = a_board(&mut test);
    let odd = take_on(
        &mut test.client,
        &mut test.world,
        hire(town, building, 0, 33),
        SIZE,
    );
    assert_eq!(odd, Err(CompanionRefusal::NotAtBoard));
    let missing = hire(town, building, board.len() as u8 + 3, 0);
    let refused = take_on(&mut test.client, &mut test.world, missing, SIZE);
    assert_eq!(refused, Err(CompanionRefusal::HirelingGone));
}

#[test]
fn someone_from_another_days_board_has_gone() {
    let mut test = with_coins();
    let (town, building, board) = a_board(&mut test);
    let before = test.client.inventory.coins_carried();
    let asked = Hire {
        day: TODAY + 1,
        ..hire(town, building, board[0].slot, 0)
    };
    let refused = take_on(&mut test.client, &mut test.world, asked, SIZE);
    assert_eq!(refused, Err(CompanionRefusal::HirelingGone));
    assert_eq!(test.client.inventory.coins_carried(), before);
    assert!(test.client.companions.kept.is_empty());
}

#[test]
fn past_the_limit_and_beds_they_are_refused() {
    let mut test = with_coins();
    let (town, building, board) = a_board(&mut test);
    // Leading's one with them, tier 1's two beds two more at the inn.
    let first = take_on(
        &mut test.client,
        &mut test.world,
        hire(town, building, board[0].slot, 0),
        SIZE,
    );
    assert!(first.is_ok());
    let second = take_on(
        &mut test.client,
        &mut test.world,
        hire(town, building, board[1].slot, 0),
        SIZE,
    );
    assert!(second.is_ok());
    let third = take_on(
        &mut test.client,
        &mut test.world,
        hire(town, building, board[2].slot, 0),
        SIZE,
    );
    assert!(third.is_ok());
    let kept = test.client.companions.kept.iter();
    assert_eq!(kept.filter(|k| k.save.at_inn).count(), 2);
    let before = test.client.inventory.coins_carried();
    let fourth = hire(town, building, board[3].slot, 0);
    let refused = take_on(&mut test.client, &mut test.world, fourth, SIZE);
    assert_eq!(refused, Err(CompanionRefusal::NoRoomForHireling));
    assert_eq!(test.client.inventory.coins_carried(), before);
}

#[test]
fn no_board_but_at_inns_and_taverns() {
    let mut test = with_coins();
    let (town, building, _) = a_board(&mut test);
    let found = crate::quests::board_today(&mut test.world, town, building).unwrap();
    assert_eq!((found.town, found.building), (town, building));
    let none = crate::quests::board_today(&mut test.world, town, u16::MAX);
    assert!(none.is_none());
}
