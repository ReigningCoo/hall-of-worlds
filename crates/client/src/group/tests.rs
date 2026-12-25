use shared::group::{GroupAsk, GroupNews};
use shared::id::Id;

use shared::companion::ShownCompanion;

use super::bars::share;
use super::entries::shown;
use super::input::ask_of;
use super::markup::{ASKED, BUTTON, PANEL};
use super::members::MEMBERS;
use super::read::apply;
use super::show::invitable;
use super::state::{Asked, GroupPanel, Row};
use crate::common::{OwnGroup, led_group};
use crate::dom::UiValue;

#[test]
fn the_markup_is_good() {
    PANEL.assert_good();
    ASKED.assert_good();
    BUTTON.assert_good();
    MEMBERS.assert_good();
}

#[test]
fn members_news_replaces_the_group_and_ended_forgets_it() {
    let (mut group, mut asked) = (OwnGroup::default(), Asked::default());
    let told = led_group();
    group.me = told.me;
    group.effects.insert(Id::for_test(9), Vec::new());
    let news = GroupNews::Members {
        leader: Id::for_test(1),
        members: told.members.clone(),
        invited: told.invited.clone(),
        size: 3,
    };
    apply(&mut group, &mut asked, &news);
    assert!(group.in_group() && group.leads() && group.full());
    assert!(group.effects.is_empty(), "a member gone is forgotten");
    apply(&mut group, &mut asked, &GroupNews::Ended);
    assert!(!group.in_group());
    assert_eq!(group.me, told.me);
}

#[test]
fn members_places_come_and_go_and_leave_with_them() {
    let (mut group, mut asked) = (led_group(), Asked::default());
    let mate = group.members[1].id;
    let spot = shared::spot::Spot::new(480, 720);
    apply(
        &mut group,
        &mut asked,
        &GroupNews::Where {
            who: mate,
            spot: Some(spot),
        },
    );
    assert_eq!(group.places.get(&mate), Some(&spot));
    apply(
        &mut group,
        &mut asked,
        &GroupNews::Where {
            who: mate,
            spot: None,
        },
    );
    assert!(group.places.is_empty());
    group.places.insert(Id::for_test(9), spot);
    let news = GroupNews::Members {
        leader: group.leader.unwrap(),
        members: group.members.clone(),
        invited: Vec::new(),
        size: 6,
    };
    apply(&mut group, &mut asked, &news);
    assert!(group.places.is_empty(), "someone not a member has no dot");
}

#[test]
fn an_invite_waits_until_answered_or_taken_back() {
    let (mut group, mut asked) = (OwnGroup::default(), Asked::default());
    let by = Id::for_test(5);
    let invited = GroupNews::Invited {
        by,
        name: "Eve".into(),
    };
    apply(&mut group, &mut asked, &invited);
    assert_eq!(asked.0, Some((by, "Eve".into())));
    let other = GroupNews::Uninvited {
        by: Id::for_test(6),
    };
    apply(&mut group, &mut asked, &other);
    assert!(asked.0.is_some(), "only its own asker takes it back");
    apply(&mut group, &mut asked, &GroupNews::Uninvited { by });
    assert!(asked.0.is_none());
}

#[test]
fn only_players_outside_the_group_can_be_invited() {
    let group = led_group();
    let seen = [
        (Id::for_test(4), "zed"),
        (Id::for_test(2), "Bob"),
        (Id::for_test(3), "Cid"),
        (Id::for_test(5), "Amy"),
        (Id::for_test(1), "Ann"),
    ];
    let found = invitable(seen.into_iter(), &group);
    let names: Vec<_> = found.iter().map(|(_, name)| name.as_str()).collect();
    assert_eq!(names, ["Amy", "zed"]);
}

#[test]
fn the_panels_controls_ask_by_the_row_pressed() {
    let mut panel = GroupPanel {
        rows: vec![Row::Member(Id::for_test(2)), Row::Invited(Id::for_test(3))],
        invitable: vec![
            (Id::for_test(4), "Dee".into()),
            (Id::for_test(5), "Eve".into()),
        ],
        chosen: Some(Id::for_test(4)),
        ..Default::default()
    };
    let choice = UiValue::Choice {
        value: "1".into(),
        index: 1,
    };
    assert_eq!(ask_of(&mut panel, "who", None, &choice), None);
    let pressed = UiValue::Pressed;
    let invite = ask_of(&mut panel, "invite", None, &pressed);
    assert_eq!(invite, Some(GroupAsk::Invite("Eve".into())));
    let remove = ask_of(&mut panel, "remove", Some(0), &pressed);
    assert_eq!(remove, Some(GroupAsk::Remove(Id::for_test(2))));
    let cancel = ask_of(&mut panel, "cancel", Some(1), &pressed);
    assert_eq!(cancel, Some(GroupAsk::Cancel(Id::for_test(3))));
    assert_eq!(ask_of(&mut panel, "remove", Some(1), &pressed), None);
    let leave = ask_of(&mut panel, "leave", None, &pressed);
    assert_eq!(leave, Some(GroupAsk::Leave));
}

#[test]
fn entries_show_the_others_with_their_effects_still_lasting() {
    let mut group = led_group();
    let bob = Id::for_test(2);
    let effects = vec![
        shared::bonus::Effect::dev_bonus(5, 0, 100),
        shared::bonus::Effect::dev_bonus(5, 0, 10),
    ];
    group.effects.insert(bob, effects);
    let entries = shown(&group, Some(50.0));
    assert_eq!(entries.len(), 1, "never the player themself");
    assert_eq!(entries[0].id, bob);
    assert_eq!(entries[0].effects.len(), 1, "an effect over is not shown");
    assert!(
        shown(&group, None)[0].effects.is_empty(),
        "nothing before the tick is known"
    );
    group.members[1].online = false;
    assert!(
        shown(&group, Some(50.0))[0].effects.is_empty(),
        "none offline"
    );
}

#[test]
fn bars_fill_by_their_share_of_the_most() {
    assert_eq!(share(5.0, 10), 0.5);
    assert_eq!(share(12.0, 10), 1.0);
    assert_eq!(share(3.0, 0), 0.0, "no Mana at all is an empty bar");
}

/// A companion of `owner`'s, shown down the left.
fn companion(n: u128, owner: u128, kind: shared::companion::CompanionKind) -> ShownCompanion {
    let mut look = crate::common::member(n, "Rex").look;
    look.companion = Some(shared::companion::CompanionLook {
        owner: Id::for_test(owner),
        owner_name: "Owner".into(),
        kind,
        out: false,
    });
    ShownCompanion {
        look,
        effects: Vec::new(),
    }
}

#[test]
fn companions_come_under_their_owner_small_in_a_group_and_full_size_alone() {
    use shared::companion::CompanionKind::{Hireling, Pet};
    let mut group = led_group();
    group.companions = vec![companion(10, 1, Pet), companion(11, 2, Hireling)];
    let entries = shown(&group, Some(0.0));
    let ids: Vec<_> = entries.iter().map(|entry| entry.id).collect();
    let id = Id::for_test;
    assert_eq!(ids, [id(10), id(2), id(11)], "the player's own first");
    assert!(entries[0].small && !entries[1].small && entries[2].small);
    assert_eq!(entries[0].bars, (true, false), "a pet: Health only");
    assert_eq!(entries[2].bars, (true, false), "no Mana told");
    group.end();
    let alone = shown(&group, Some(0.0));
    assert_eq!(alone.len(), 1, "their own kept after the group ends");
    assert!(!alone[0].small, "full size alone");
}

#[test]
fn the_companions_section_asks_for_a_new_stance_or_the_panel() {
    use crate::common::companions::{OwnCompanions, stance_value};
    use shared::companion::{Companion, CompanionAsk, Owned, Stance};
    let who = Id::for_test(5);
    let owner = shared::protocol::CharacterId(Id::for_test(1));
    let owned = OwnCompanions {
        owned: vec![Owned {
            companion: Companion::pet(who, owner, "Rex".into()),
            look: crate::common::member(5, "Rex").look,
            with_you: true,
            waiting: false,
            kit: None,
        }],
    };
    let rows = [who];
    let ask = |stance| {
        let value = UiValue::Choice {
            index: 0,
            value: stance_value(stance),
        };
        super::companions::ask_of(&rows, &owned, "companion_stance", Some(0), &value)
    };
    assert_eq!(ask(Stance::Follow), None, "already following");
    let stance = Stance::GuardMe;
    assert_eq!(ask(stance), Some(Ok(CompanionAsk::Stance { who, stance })));
    let pressed = super::companions::ask_of(&rows, &owned, "companions", None, &UiValue::Pressed);
    assert_eq!(pressed, Some(Err(())));
}

/// An element takes the pointer over all of its box, and a form in the strip
/// would be as wide as the window.
#[test]
fn nothing_as_wide_as_the_window_is_in_front_of_the_map() {
    let mut app = crate::dom::test_app();
    app.add_systems(bevy::prelude::Startup, super::members::spawn_members);
    app.update();
    app.update();
    crate::dom::test_find(&mut app, "group_members/entries");
    let world = app.world_mut();
    let mut elements = world.query::<&crate::dom::Element>();
    assert!(
        elements
            .iter(world)
            .all(|on| on.tag != crate::dom::Tag::Form)
    );
}

/// A group that ended while the connection was lost is never told of; one
/// still there is told again after the welcome.
#[test]
fn a_group_is_forgotten_at_the_first_welcome_after_losing_the_connection() {
    use bevy::prelude::*;

    use super::state::MayHaveEnded;
    use crate::connection::{ConnectionGone, FromServer, welcome_for_test};

    let mut group = led_group();
    // As the welcome says: the same character.
    group.me = None;
    let mut app = App::new();
    app.insert_resource(group)
        .insert_resource(Asked(Some((Id::for_test(5), "Bo".into()))))
        .init_resource::<MayHaveEnded>()
        .init_resource::<Time>()
        .add_message::<FromServer>()
        .add_observer(super::read::doubt_when_gone)
        .add_systems(Update, super::read::read_server);
    let welcomed = |app: &mut App| {
        app.world_mut()
            .write_message(FromServer(welcome_for_test()));
        app.update();
        app.world().resource::<OwnGroup>().in_group()
    };
    assert!(welcomed(&mut app), "moved to another world");
    app.world_mut().trigger(ConnectionGone);
    assert!(app.world().resource::<Asked>().0.is_none());
    assert!(!welcomed(&mut app));
}
