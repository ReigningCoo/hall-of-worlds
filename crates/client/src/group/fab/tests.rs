use super::*;
use shared::id::Id;

#[test]
fn invites_and_members_greyed_by_the_group() {
    let them = Id::stand_in(7);
    let mut group = OwnGroup {
        me: Some(Id::stand_in(1)),
        ..OwnGroup::default()
    };
    // In no group: anyone may be invited, no one promoted.
    assert_eq!(invite_refused(&group, them), None);
    assert_eq!(member_refused(&group, them), Some("Not in your group"));
    group.leader = Some(Id::stand_in(2));
    assert_eq!(
        invite_refused(&group, them),
        Some("Only the leader invites")
    );
    group.invited.push((them, "Ann".to_owned()));
    assert_eq!(invite_refused(&group, them), Some("Already in your group"));
}
