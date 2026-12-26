//! A character's own arrow trap: loaded with up to 12 of the arrows they
//! carry as it is set, never set with none, shooting those very arrows and
//! giving back what is left of them.

use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::ItemForm;
use shared::protocol::{ClientMessage, Landed};
use shared::ranged::{Ammo, AmmoMake, Head, roll_ammo};
use shared::rng::Seed;
use shared::trap::{
    ARROW_VOLLEY, Device, MOST_LOADED, SetRefused, TrapAsk, TrapAt, TrapForm, TrapPiece,
};

use super::own_tests::work;
use super::play_tests::{cave, place, trap};
use super::{TrapNow, Victim, set_off, traps_on};
use crate::connections::tests::TestClient;
use crate::ids::new_id;

const ARROW_TRAP: TrapPiece = TrapPiece::Device(Device::ArrowTrap);

/// A player in a cave beside a wall, carrying an arrow trap and `arrows`
/// fire arrows, and the ask to set it in that wall.
fn by_a_wall(arrows: u32) -> (TestClient, TrapAsk) {
    let mut test = cave().test;
    let level = test.client.visit.as_ref().unwrap().cells();
    let (left, top, width, height) = level.bounds();
    let (x, y) = (top..top + height)
        .flat_map(|y| (left..left + width).map(move |x| (x, y)))
        .find(|&(x, y)| level.is_walkable(x, y) && level.cell(x + 1, y).is_wall())
        .expect("a wall to the east of somewhere");
    test.send(&[ClientMessage::DevTeleport { x, y }]);
    let mut item = Item::new(new_id(), ItemKind::Trap);
    item.form = Some(ItemForm::Trap(TrapForm { piece: ARROW_TRAP }));
    let id = item.id;
    let mut given = vec![item];
    if arrows > 0 {
        let make = AmmoMake {
            ammo: Ammo::Arrow,
            head: Some(Head::Fire),
            damaged: false,
        };
        let form = roll_ammo(&mut Seed::new(3).rng(), ItemKind::Arrow, Some(make), None);
        let mut stack = Item::new(new_id(), ItemKind::Arrow);
        stack.form = Some(ItemForm::Ammo(form.expect("made")));
        stack.count = arrows;
        given.push(stack);
    }
    for item in given {
        (test.client.inventory)
            .give(item, StackLimits::NONE, &mut new_id)
            .expect("room");
    }
    let (x, y) = (x as i32, y as i32);
    let ask = TrapAsk::Set {
        item: id,
        at: TrapAt::Wall {
            x,
            y,
            wall: (x + 1, y),
        },
        after: None,
    };
    (test, ask)
}

/// Every arrow carried in the player's own grid.
fn carried(test: &TestClient) -> u32 {
    (test.client.inventory.items.iter())
        .filter(|placed| placed.item.kind == ItemKind::Arrow)
        .map(|placed| placed.item.count())
        .sum()
}

#[test]
fn it_takes_twelve_arrows_carried_and_shoots_and_gives_back_those() {
    let (mut test, ask) = by_a_wall(20);
    let landed = work(&mut test, ask, ARROW_TRAP);
    let took = landed.iter().find_map(|landed| match landed {
        Landed::TrapSet(Ok(laid)) => Some(laid.arrows),
        _ => None,
    });
    assert_eq!(took, Some(MOST_LOADED), "{landed:?}");
    assert_eq!(carried(&test), 20 - u32::from(MOST_LOADED));

    let at = place(&test);
    let id = traps_on(&mut test.world, at)[0].id;
    let now = TrapNow::of(&test.world);
    let clients = std::slice::from_mut(&mut test.client);
    set_off(&mut test.world, clients, (at, id), Victim::Nobody, now);
    let left = trap(&mut test, id);
    assert_eq!(left.arrows, MOST_LOADED - ARROW_VOLLEY);

    let back = super::disarm::back_items(&left);
    let arrows: Vec<&Item> = (back.iter())
        .filter(|item| item.kind == ItemKind::Arrow)
        .collect();
    assert_eq!(arrows.len(), 1);
    assert_eq!(arrows[0].count(), u32::from(left.arrows));
    let head = arrows[0].ammo().and_then(|form| form.make.head);
    assert_eq!(head, Some(Head::Fire), "the ones put in");
}

#[test]
fn with_no_arrows_it_isnt_set() {
    let (mut test, ask) = by_a_wall(0);
    let landed = work(&mut test, ask, ARROW_TRAP);
    assert!(
        landed.contains(&Landed::TrapSet(Err(SetRefused::NoArrows))),
        "{landed:?}"
    );
    let at = place(&test);
    assert!(traps_on(&mut test.world, at).is_empty());
    assert_eq!(test.client.inventory.carried_traps().len(), 1, "kept");
}
