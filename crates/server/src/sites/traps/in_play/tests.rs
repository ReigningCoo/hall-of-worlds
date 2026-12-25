use super::*;

/// Mobs about are found where they are now; one no longer about, and a
/// player, stay as they were.
#[test]
fn whoever_set_a_trap_off_is_found_where_they_are_now() {
    let (old, new) = ((SiteId::Wilderness, 1), (SiteId::Wilderness, 2));
    let (here, gone) = (Id::for_test(1), Id::for_test(2));
    let victims = [
        Victim::Mob {
            place: old,
            id: here,
        },
        Victim::Mob {
            place: old,
            id: gone,
        },
        Victim::Player(here),
    ];
    let place = TrapPlace {
        site: SiteId::Wilderness,
        index: 0,
    };
    let due = victims.map(|victim| Due {
        place,
        trap: Id::for_test(3),
        due_ms: 0,
        victim,
    });
    let mut traps = TrapsInPlay {
        due: due.to_vec(),
        ..Default::default()
    };
    traps.follow(&MobPlaces::from([(here, new)]));
    let found: Vec<Victim> = traps.due.iter().map(|due| due.victim).collect();
    let moved = Victim::Mob {
        place: new,
        id: here,
    };
    assert_eq!(found, [moved, victims[1], victims[2]]);
}
