use bevy::prelude::*;
use shared::body::Side;
use shared::combat::{DamageType, Struck};
use shared::hit_location::PartKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::Points;

use super::super::Others;
use super::{Harmed, flash_harmed, harmed, was_critical};
use crate::common::Fallen;
use crate::connection::FromServer;
use crate::view3d::TokenFlash;

fn hit(target: Option<Id>, harm: Points) -> ServerMessage {
    hit_on(target, harm, None)
}

fn hit_on(target: Option<Id>, harm: Points, struck: Option<Struck>) -> ServerMessage {
    ServerMessage::AbilityLanded {
        who: target.is_none().then(|| Id::for_test(9)),
        target,
        landed: Landed::Hit {
            harm,
            left: 500,
            struck,
            critical: false,
            kind: shared::combat::HarmKind::Blow,
        },
    }
}

#[test]
fn blows_that_harm_flash_whoever_took_them() {
    let mob = Id::for_test(1);
    let harm = Points::whole(3);
    assert_eq!(
        harmed(&hit(Some(mob), harm)),
        Some((Harmed::Other(mob), None))
    );
    assert_eq!(harmed(&hit(None, harm)), Some((Harmed::Player, None)));
    let seen = ServerMessage::Harmed {
        id: mob,
        harm: Points::whole(1),
        left: 10,
        struck: None,
        critical: false,
        kind: shared::combat::HarmKind::Blow,
    };
    assert_eq!(harmed(&seen), Some((Harmed::Other(mob), None)));
}

#[test]
fn a_blow_flashes_the_place_it_struck() {
    let mob = Id::for_test(1);
    let struck = Some(Struck {
        part: PartKind::Forearm,
        side: Some(Side::Left),
        damage: DamageType::Cut,
    });
    let blow = hit_on(Some(mob), Points::whole(2), struck);
    assert_eq!(harmed(&blow), Some((Harmed::Other(mob), struck)));
    let seen = ServerMessage::Harmed {
        id: mob,
        harm: Points::whole(1),
        left: 10,
        struck,
        critical: false,
        kind: shared::combat::HarmKind::Blow,
    };
    assert_eq!(harmed(&seen), Some((Harmed::Other(mob), struck)));
}

#[test]
fn blows_that_do_no_harm_and_other_messages_flash_nobody() {
    assert_eq!(harmed(&hit(Some(Id::for_test(1)), Points::ZERO)), None);
    assert_eq!(harmed(&hit(None, Points::ZERO)), None);
    let fizzled = ServerMessage::AbilityLanded {
        who: None,
        target: Some(Id::for_test(1)),
        landed: Landed::Fizzled,
    };
    assert_eq!(harmed(&fizzled), None);
}

#[test]
fn critical_hits_are_marked() {
    let mob = Id::for_test(1);
    let mut blow = hit(Some(mob), Points::whole(2));
    assert!(!was_critical(&blow));
    if let ServerMessage::AbilityLanded {
        landed: Landed::Hit { critical, .. },
        ..
    } = &mut blow
    {
        *critical = true;
    }
    assert!(was_critical(&blow));
    let seen = ServerMessage::Harmed {
        id: mob,
        harm: Points::whole(1),
        left: 10,
        struck: None,
        critical: true,
        kind: shared::combat::HarmKind::Blow,
    };
    assert!(was_critical(&seen));
}

/// The blow that killed someone is told after they have gone.
#[test]
fn the_fallen_flash_for_the_blow_that_killed_them() {
    let mob = Id::for_test(1);
    let mut app = App::new();
    app.init_resource::<Others>()
        .add_message::<FromServer>()
        .add_systems(Update, flash_harmed);
    let token = app.world_mut().spawn(Fallen {
        id: mob,
        since: 0.0,
    });
    let token = token.id();
    app.world_mut()
        .write_message(FromServer(hit(Some(mob), Points::whole(2))));
    app.update();
    assert!(app.world().entity(token).contains::<TokenFlash>());
}
