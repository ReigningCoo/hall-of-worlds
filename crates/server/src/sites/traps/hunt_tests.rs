//! Snare hunting (traps plan PR 10): a character's snare in the wilderness
//! catching small game by world time and leaving its body, and setting one
//! there while other traps are refused.

use shared::herb::MINUTES_PER_DAY;
use shared::item::{Item, Quality, StackLimits};
use shared::item_form::ItemForm;
use shared::mob::small_game;
use shared::protocol::{ClientMessage, Landed, ServerMessage};
use shared::trap::{
    CATCH_LIVES_SECONDS, Device, OWN_TRAP_SECONDS, SNARE_GAME_GRAMS, SetRefused, SetTrap, TrapAsk,
    TrapAt, TrapForm, TrapPiece, work_ms,
};

use super::hunt::{WILD_TRAPS, hunt};
use super::{TrapNow, traps_on};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

const SNARE: TrapPiece = TrapPiece::Device(Device::Snare);

/// A wilderness cell near the start whose land has small game.
fn land_with_game(test: &TestClient) -> (i64, i64) {
    let (sx, sy) = test.client.character.world_position;
    let wild = &test.world.wilderness.wild;
    for d in 0..200 {
        for (px, py) in [(sx + d, sy), (sx - d, sy), (sx, sy + d), (sx, sy - d)] {
            if !small_game(test.world.habitat_at((px, py)), SNARE_GAME_GRAMS).is_empty() {
                return wild.centre_of(px, py);
            }
        }
    }
    panic!("no land with small game near the start");
}

fn snare_at((x, y): (i64, i64), test: &TestClient) -> SetTrap {
    let at = TrapAt::Cell {
        x: x as i32,
        y: y as i32,
    };
    let me = test.client.entity_id();
    let mut trap = SetTrap::own(new_id(), SNARE, at, Quality::Legendary, me, 0);
    trap.expires = None;
    trap.trapping = 100;
    trap
}

#[test]
fn snares_in_the_wilderness_catch_small_game_by_world_time() {
    let mut test = TestClient::new();
    let (x, y) = land_with_game(&test);
    let traps: Vec<SetTrap> = (0..4).map(|i| snare_at((x + i, y), &test)).collect();
    let level = (test.world.site_mut(WILD_TRAPS.site).levels)
        .entry(WILD_TRAPS.index)
        .or_default();
    level.traps.get_or_insert_default().extend(traps.clone());
    let now = TrapNow::of(&test.world);
    hunt(&mut test.world, now);
    assert!(
        traps_on(&mut test.world, WILD_TRAPS)
            .iter()
            .all(|t| !t.spent)
    );
    let start = test.world.minutes();
    test.world
        .set_time(Some(start + MINUTES_PER_DAY as f64), None);
    hunt(&mut test.world, now);
    let kept = traps_on(&mut test.world, WILD_TRAPS).to_vec();
    let game = small_game(test.world.habitat_at((x / 16, y / 16)), SNARE_GAME_GRAMS);
    let level = &test.world.site(WILD_TRAPS.site).levels[&WILD_TRAPS.index];
    let caught = kept.iter().filter(|trap| trap.spent).count();
    assert!(caught > 0, "a day at the best chance catches something");
    assert_eq!(level.corpses.len(), caught, "a body for each catch");
    for body in level.corpses.values() {
        let (bx, by) = body.look.at.cell();
        let spent = kept.iter().find(|t| t.at.cell() == (bx as i32, by as i32));
        assert!(spent.is_some_and(|t| t.spent), "in its trap's cell");
        assert!(game.iter().any(|(kind, _)| *kind == body.look.kind));
        assert!(!body.corpse.is_empty(), "with parts to butcher");
        // Alive a real day, then dead as long as the trap stays.
        let now = crate::quests::unix_now().max(0) as u64;
        assert!(body.is_alive(now + CATCH_LIVES_SECONDS - 60));
        assert!(!body.is_alive(now + CATCH_LIVES_SECONDS + 60));
        assert!(!body.gone(now + OWN_TRAP_SECONDS - 60, false));
        assert!(body.gone(now + OWN_TRAP_SECONDS + 60, false));
    }
}

/// Gives the player a trap item of `piece`; its id.
fn give(test: &mut TestClient, piece: TrapPiece) -> shared::id::Id {
    let mut item = Item::new(new_id(), piece.kind());
    item.form = Some(ItemForm::Trap(TrapForm { piece }));
    let id = item.id;
    let inventory = &mut test.client.inventory;
    inventory
        .give(item, StackLimits::NONE, &mut new_id)
        .unwrap();
    id
}

/// Sets `piece` where the player stands: what landed.
fn set_here(test: &mut TestClient, piece: TrapPiece) -> Vec<Landed> {
    let item = give(test, piece);
    let (x, y) = test.client.visit.as_ref().unwrap().position();
    let at = TrapAt::Cell {
        x: x as i32,
        y: y as i32,
    };
    let ask = TrapAsk::Set {
        item,
        at,
        after: None,
    };
    let mut answers = test.send(&[ClientMessage::Trap(ask)]);
    test.land_for(work_ms(piece) / 50 + 5);
    answers.extend(std::iter::from_fn(|| test.end.receive().unwrap()));
    (answers.into_iter())
        .filter_map(|message| match message {
            ServerMessage::AbilityLanded { landed, .. } => Some(landed),
            _ => None,
        })
        .collect()
}

#[test]
fn only_hunting_traps_are_set_in_the_wilderness() {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::Down]);
    assert!(test.client.visit.as_ref().unwrap().is_wilderness());
    let caltrops = TrapPiece::Device(Device::Caltrops);
    let refused = set_here(&mut test, caltrops);
    assert!(
        refused.contains(&Landed::TrapSet(Err(SetRefused::NotHere))),
        "{refused:?}"
    );
    let landed = set_here(&mut test, SNARE);
    let set = |landed: &Landed| matches!(landed, Landed::TrapSet(Ok(_)));
    assert!(landed.iter().any(set), "{landed:?}");
    let traps = traps_on(&mut test.world, WILD_TRAPS);
    assert_eq!(traps.len(), 1);
    assert_eq!(traps[0].piece, SNARE);
}
