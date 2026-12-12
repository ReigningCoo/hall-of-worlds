use shared::combat::HarmKind;
use shared::id::Id;
use shared::protocol::{Landed, ServerMessage};
use shared::vitals::Points;

use super::{Told, What, Whose, told};

fn hit(target: Option<Id>, harm: Points, kind: HarmKind, critical: bool) -> ServerMessage {
    ServerMessage::AbilityLanded {
        who: target.is_none().then(|| Id::for_test(9)),
        target,
        landed: Landed::Hit {
            harm,
            left: 500,
            struck: None,
            critical,
            kind,
        },
    }
}

#[test]
fn the_players_own_blows_and_those_on_them_are_their_own() {
    let mob = Id::for_test(1);
    let harm = Points::whole(12);
    assert_eq!(
        told(&hit(Some(mob), harm, HarmKind::Blow, true)),
        Some(Told {
            whose: Whose::Other(mob),
            what: What::Harm(HarmKind::Blow),
            amount: harm,
            critical: true,
            own: true,
        })
    );
    let on_me = told(&hit(None, harm, HarmKind::Magic, false)).unwrap();
    assert_eq!(on_me.whose, Whose::Player);
    assert_eq!(on_me.what, What::Harm(HarmKind::Magic));
}

#[test]
fn harm_seen_is_someone_elses_fight() {
    let mob = Id::for_test(1);
    let seen = ServerMessage::Harmed {
        id: mob,
        harm: Points::whole(3),
        left: 400,
        struck: None,
        critical: false,
        kind: HarmKind::Poison,
    };
    let seen = told(&seen).unwrap();
    assert_eq!(seen.whose, Whose::Other(mob));
    assert_eq!(seen.what, What::Harm(HarmKind::Poison));
    assert!(!seen.own);
}

#[test]
fn healing_is_told_and_nothing_done_is_not() {
    let healed = ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Healed {
            amount: Points::whole(5),
            left: 900,
        },
    };
    assert_eq!(told(&healed).unwrap().what, What::Heal);
    assert_eq!(told(&hit(None, Points::ZERO, HarmKind::Blow, false)), None);
    let fizzled = ServerMessage::AbilityLanded {
        who: None,
        target: None,
        landed: Landed::Fizzled,
    };
    assert_eq!(told(&fizzled), None);
}
