use super::*;

fn ids() -> (Id, Id, Id) {
    (Id::for_test(1), Id::for_test(2), Id::for_test(3))
}

fn swing(who: Id, target: Option<Id>) -> Acted {
    Acted {
        who,
        ability: Ability::Attack,
        target,
        lands_in: 4,
        ready_in: 10,
        cancelled: false,
        told: None,
    }
}

#[test]
fn an_onlooker_hears_who_swung_at_whom() {
    let (who, target, me) = ids();
    let told = swing(who, Some(target)).told_to(me);
    assert_eq!(
        told,
        ServerMessage::AbilityStarted {
            who: Some(who),
            ability: Ability::Attack,
            target: Some(target),
            lands_in: 4,
            ready_in: 10,
        }
    );
}

#[test]
fn aimed_at_the_one_told_it_has_no_target_and_at_themselves_names_them() {
    let (who, _, me) = ids();
    let at_me = swing(who, Some(me)).told_to(me);
    assert!(matches!(
        at_me,
        ServerMessage::AbilityStarted { target: None, .. }
    ));
    let at_self = swing(who, None).told_to(me);
    let ServerMessage::AbilityStarted { target, .. } = at_self else {
        panic!("{at_self:?}");
    };
    assert_eq!(target, Some(who));
}

#[test]
fn called_off_is_told_as_cancelled() {
    let (who, target, me) = ids();
    let one = Acted {
        cancelled: true,
        ..swing(who, Some(target))
    };
    assert_eq!(
        one.told_to(me),
        ServerMessage::AbilityLanded {
            who: Some(who),
            target: Some(target),
            landed: Landed::Cancelled,
        }
    );
}

#[test]
fn a_players_own_start_is_taken_and_others_are_not() {
    let (who, target, _) = ids();
    let own = ServerMessage::AbilityStarted {
        who: None,
        ability: Ability::Attack,
        target: Some(target),
        lands_in: 4,
        ready_in: 10,
    };
    assert_eq!(Acted::of_player(who, &own), Some(swing(who, Some(target))));
    let others = ServerMessage::AbilityStarted {
        who: Some(target),
        ability: Ability::Attack,
        target: None,
        lands_in: 4,
        ready_in: 10,
    };
    assert_eq!(Acted::of_player(who, &others), None);
}
