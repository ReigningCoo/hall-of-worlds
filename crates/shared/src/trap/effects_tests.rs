use super::*;
use crate::fungus::{Eater, Guarded};
use crate::id::Id;
use crate::item::{ItemKind, Quality};
use crate::ranged::roll_ammo;
use crate::rng::Seed;
use crate::spot::{CELL_SPAN, Spot};

fn trap(device: Device, at: TrapAt) -> SetTrap {
    SetTrap::new(
        Id::for_test(7),
        TrapPiece::Device(device),
        at,
        Quality::Common,
        Setter::Site,
    )
}

#[test]
fn arrows_leave_from_the_wall_face_and_fly_at_the_target() {
    let at = TrapAt::Wall {
        x: 4,
        y: 4,
        wall: (5, 4),
    };
    let from = arrow_from(at);
    let middle = Spot::middle_of((4, 4));
    assert!(from.x > middle.x && from.x < middle.x + CELL_SPAN / 2);
    assert_eq!(from.y, middle.y);
    assert_eq!(from.cell(), (4, 4));
    let mut set = trap(Device::ArrowTrap, at);
    set.arrows = 8;
    assert_eq!(volley(&set), ARROW_VOLLEY);
    let ammo = roll_ammo(&mut Seed::new(1).rng(), ItemKind::Arrow, None, None).unwrap();
    let target = Spot::middle_of((1, 4));
    let (heading, loosed) = arrow_shot(&set, &ammo, (from, target), (0, 0)).unwrap();
    let aimed = crate::facing::Heading::towards(from, target).unwrap();
    assert!(heading.apart(aimed) <= ARROW_SPREAD as u16 + 1);
    assert!(loosed.shot.harm > 0 && loosed.shot.skill.is_none());
    assert!(arrow_shot(&set, &ammo, (from, from), (0, 0)).is_none());
}

#[test]
fn a_wall_trap_faces_straight_out_and_a_chests_no_way() {
    let wall = (5, 4);
    let ahead = arrow_ahead(TrapAt::Wall { x: 4, y: 4, wall }).unwrap();
    assert_eq!(ahead, Spot::middle_of((3, 4)));
    assert_eq!(arrow_ahead(TrapAt::Chest { x: 4, y: 4 }), None);
}

#[test]
fn a_volley_spends_its_arrows() {
    let mut set = trap(Device::ArrowTrap, TrapAt::Cell { x: 0, y: 0 });
    set.arrows = 4;
    set.went_off(0);
    assert_eq!((set.arrows, set.spent), (1, false));
    assert_eq!(volley(&set), 1);
    set.went_off(0);
    assert_eq!((set.arrows, set.spent), (0, true));
}

#[test]
fn bursts_and_areas() {
    assert_eq!(Device::Gas.burst(), Some((Burst::Spores, CLOUD_SECONDS)));
    assert_eq!(Device::Flaming(Fuel::Pitch).burst().unwrap().0, Burst::Fire);
    assert_eq!(Device::Snare.burst(), None);
    assert_eq!(area_cells((2, 2), 0), vec![(2, 2)]);
    assert_eq!(area_cells((2, 2), 1).len(), 9);
    assert!(in_area((2, 2), 1, (3, 1)) && !in_area((2, 2), 1, (4, 2)));
}

#[test]
fn spores_are_breathed_and_kept_off_by_a_covered_mouth() {
    let set = trap(Device::Gas, TrapAt::Cell { x: 0, y: 0 });
    let def = spores_of(&set).expect("breathed fungi exist");
    let poison = def.poison.as_ref().unwrap();
    assert_eq!(poison.trigger, crate::fungus::Trigger::Breathed);
    let eater = Eater {
        most_health: 100,
        easy: false,
    };
    let bare = Guarded {
        hands: false,
        mouth: false,
    };
    assert!(breathe(&set, bare, 0, eater).is_some());
    let covered = Guarded {
        hands: false,
        mouth: true,
    };
    assert!(breathe(&set, covered, 0, eater).is_none());
}
