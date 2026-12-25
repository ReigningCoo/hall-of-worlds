use bevy::prelude::*;
use shared::companion::{
    Companion, CompanionAsk, CompanionNews, CompanionRefusal, Owned, Pay, Script, Stance,
};
use shared::id::Id;
use shared::protocol::{CharacterId, ServerMessage};

use super::fab::{stance_items, stance_key, stance_of_key};
use super::input::{ask_of, dismiss_question};
use super::markup::{NAMING, PANEL};
use super::naming::Naming;
use super::read::{read_server, take};
use super::script::{script_of, script_options, script_value};
use super::show::{may_place, what};
use crate::common::companions::{OwnCompanions, stance_value};
use crate::common::{FabState, ProgressAsk, Wording};
use crate::connection::FromServer;
use crate::dom::UiValue;
use crate::notices::Notify;

fn owned(n: u128, hireling: bool) -> Owned {
    let (id, owner) = (Id::for_test(n), CharacterId(Id::for_test(1)));
    let companion = match hireling {
        true => Companion::hireling(id, owner, "Tom".into(), Pay::default()),
        false => Companion::pet(id, owner, "Rex".into()),
    };
    Owned {
        companion,
        look: crate::common::member(n, "Rex").look,
        with_you: true,
        waiting: false,
        kit: None,
    }
}

fn lang() -> shared::lang::Lang {
    shared::lang::Lang::new(shared::lang::Language::English)
}

#[test]
fn the_markup_is_good() {
    PANEL.assert_good();
    NAMING.assert_good();
}

#[test]
fn only_pets_newly_owned_after_joining_wait_to_be_named() {
    let (mut naming, mut kept) = (Naming::default(), OwnCompanions::default());
    let hear = |naming: &mut Naming, kept: &mut OwnCompanions, news: CompanionNews| {
        naming.hear(kept, &news);
        take(kept, &news, &lang());
    };
    // Told them all on joining: none is new.
    hear(
        &mut naming,
        &mut kept,
        CompanionNews::All(vec![owned(2, false)]),
    );
    assert!(naming.waiting.is_empty());
    // A pet bought, then a hireling hired: only the pet is asked about.
    let more = vec![owned(2, false), owned(3, false), owned(4, true)];
    hear(&mut naming, &mut kept, CompanionNews::All(more));
    assert_eq!(naming.waiting, vec![(Id::for_test(3), true)]);
    // Rename puts one first, not new.
    naming.rename(Id::for_test(2));
    assert_eq!(naming.waiting[0], (Id::for_test(2), false));
}

#[test]
fn news_keeps_every_companion_and_changes_one() {
    let mut kept = OwnCompanions::default();
    let all = CompanionNews::All(vec![owned(5, false), owned(6, true)]);
    assert_eq!(take(&mut kept, &all, &lang()), None);
    let mut changed = owned(6, true);
    changed.companion.stance = Stance::Stay;
    take(
        &mut kept,
        &CompanionNews::Changed(Box::new(changed)),
        &lang(),
    );
    assert_eq!(kept.owned.len(), 2);
    let stance = kept.get(Id::for_test(6)).map(|one| one.companion.stance);
    assert_eq!(stance, Some(Stance::Stay));
    take(
        &mut kept,
        &CompanionNews::Changed(Box::new(owned(7, false))),
        &lang(),
    );
    assert_eq!(kept.owned.len(), 3, "one not known yet is added");
}

#[test]
fn a_refusal_is_said_in_its_words() {
    let mut kept = OwnCompanions::default();
    let news = CompanionNews::Refused(CompanionRefusal::NotYours);
    let words = take(&mut kept, &news, &lang()).expect("said");
    assert!(!words.starts_with("companion-"), "worded: {words}");
}

#[test]
fn stance_keys_come_back_and_the_one_held_is_greyed() {
    for stance in Stance::ALL {
        assert_eq!(stance_of_key(&stance_key(stance)), Some(stance));
    }
    assert_eq!(stance_of_key("companion.panel"), None);
    let items = stance_items(Some(Stance::Assist));
    assert_eq!(items.len(), Stance::ALL.len());
    for (item, stance) in items.iter().zip(Stance::ALL) {
        let greyed = matches!(item.state, FabState::Unable(_));
        assert_eq!(greyed, stance == Stance::Assist);
    }
}

#[test]
fn a_row_asks_for_a_new_stance_only() {
    let kept = OwnCompanions {
        owned: vec![owned(5, false)],
    };
    let rows = [Id::for_test(5)];
    let choose = |stance| UiValue::Choice {
        index: 0,
        value: stance_value(stance),
    };
    let ask = ask_of(&rows, &kept, "stance", Some(0), &choose(Stance::Passive));
    let wanted = CompanionAsk::Stance {
        who: Id::for_test(5),
        stance: Stance::Passive,
    };
    assert_eq!(ask, Some(wanted));
    assert_eq!(
        ask_of(&rows, &kept, "stance", Some(0), &choose(Stance::Follow)),
        None
    );
    assert_eq!(
        ask_of(&rows, &kept, "stance", Some(3), &choose(Stance::Stay)),
        None
    );
}

#[test]
fn rows_say_what_each_is() {
    let mut pet = owned(5, false);
    assert_eq!(what(&pet), "Pet");
    pet.waiting = true;
    assert_eq!(what(&pet), "Pet, waiting in your room");
    pet.with_you = false;
    pet.waiting = false;
    assert_eq!(what(&pet), "Pet, at the inn");
}

#[test]
fn a_hirelings_scripts_are_its_own_then_each_greyed_with_what_it_lacks() {
    let mut hireling = owned(6, true);
    hireling.kit = Some(shared::companion::Kit {
        ranged: true,
        ..Default::default()
    });
    let (options, greyed) = script_options(&hireling);
    assert_eq!(
        options[0],
        ("own".to_owned(), "Its own (Archer)".to_owned())
    );
    assert_eq!(options.len(), 1 + Script::ALL.len());
    let healer = 1 + Script::ALL
        .iter()
        .position(|&s| s == Script::Healer)
        .unwrap();
    assert_eq!(options[healer].1, "Healer (no healing spell)");
    assert!(greyed[healer]);
    let archer = 1 + Script::ALL
        .iter()
        .position(|&s| s == Script::Archer)
        .unwrap();
    assert_eq!(options[archer].1, "Archer");
    assert!(!greyed[archer] && !greyed[0]);
    for script in [None, Some(Script::Caster)] {
        assert_eq!(script_of(&script_value(script)), Some(script));
    }
}

#[test]
fn a_script_or_toggle_chosen_asks_the_server_once() {
    let kept = OwnCompanions {
        owned: vec![owned(5, true)],
    };
    let rows = [Id::for_test(5)];
    let who = Id::for_test(5);
    let pick = |value: &str| UiValue::Choice {
        index: 0,
        value: value.to_owned(),
    };
    let ask = ask_of(
        &rows,
        &kept,
        "script",
        Some(0),
        &pick(&script_value(Some(Script::Berserker))),
    );
    let script = Some(Script::Berserker);
    assert_eq!(ask, Some(CompanionAsk::Script { who, script }));
    assert_eq!(ask_of(&rows, &kept, "script", Some(0), &pick("own")), None);
    let ask = ask_of(&rows, &kept, "hold", Some(0), &UiValue::Flag(true));
    let toggles = shared::companion::Toggles {
        hold: true,
        ..Default::default()
    };
    assert_eq!(ask, Some(CompanionAsk::Toggles { who, toggles }));
    // Another ticked before the server answers keeps the first.
    let mut held = kept.clone();
    held.set_toggles(who, toggles);
    let ask = ask_of(&rows, &held, "potions", Some(0), &UiValue::Flag(false));
    let toggles = shared::companion::Toggles {
        potions: false,
        ..toggles
    };
    assert_eq!(ask, Some(CompanionAsk::Toggles { who, toggles }));
    assert_eq!(
        ask_of(&rows, &kept, "coins", Some(0), &UiValue::Flag(true)),
        None
    );
}

#[test]
fn leave_here_and_call_ask_only_at_the_inn_and_never_to_leave_an_escort() {
    let kept = OwnCompanions {
        owned: vec![owned(5, true)],
    };
    let rows = [Id::for_test(5)];
    let who = Id::for_test(5);
    let leave = ask_of(&rows, &kept, "leave", Some(0), &UiValue::Pressed);
    assert_eq!(leave, Some(CompanionAsk::Leave(who)));
    let call = ask_of(&rows, &kept, "call", Some(0), &UiValue::Pressed);
    assert_eq!(call, Some(CompanionAsk::Call(who)));
    let mut one = owned(5, true);
    assert!(may_place(&one, true));
    assert!(!may_place(&one, false));
    one.companion.kind = shared::companion::CompanionKind::Escort;
    assert!(!may_place(&one, true));
    one.with_you = false;
    assert!(may_place(&one, true));
}

#[test]
fn dismiss_asks_in_words_for_a_hireling_or_a_pet() {
    assert!(dismiss_question(&owned(5, true)).starts_with("Dismiss Tom?"));
    assert!(dismiss_question(&owned(6, false)).starts_with("Let Rex go?"));
    let mut tom = owned(5, true);
    tom.companion.owe_share(12);
    assert!(dismiss_question(&tom).contains("pay the 12 copper you owe"));
}

#[test]
fn a_row_is_one_narrow_column() {
    // Its controls wrap in it, so that the panel fits a small window.
    assert_eq!(PANEL.source.matches("<td").count(), 1);
    assert!(PANEL.source.contains("<div width=\"400\">"));
}

/// Whether what reads the companions would draw itself again.
#[derive(Resource, Default)]
struct DrawnAgain(bool);

#[test]
fn only_news_of_what_is_owned_draws_the_panel_again() {
    let mut app = App::new();
    app.init_resource::<OwnCompanions>()
        .init_resource::<Naming>()
        .init_resource::<DrawnAgain>()
        .insert_resource(Wording(lang()))
        .add_message::<FromServer>()
        .add_message::<Notify>()
        .add_message::<ProgressAsk>()
        .add_systems(
            Update,
            (
                read_server,
                |owned: Res<OwnCompanions>, mut again: ResMut<DrawnAgain>| {
                    again.0 = owned.is_changed();
                },
            )
                .chain(),
        );
    app.update();
    let mut drawn_again = |news| {
        let message = ServerMessage::Companion(news);
        app.world_mut().write_message(FromServer(message));
        app.update();
        app.world().resource::<DrawnAgain>().0
    };
    assert!(drawn_again(CompanionNews::All(vec![owned(5, true)])));
    let refused = CompanionRefusal::TooManyPets { most: 1 };
    assert!(!drawn_again(CompanionNews::Refused(refused)));
    let changed = CompanionNews::Changed(Box::new(owned(5, true)));
    assert!(drawn_again(changed));
}
