use shared::companion::{
    Companion, CompanionAsk, CompanionNews, CompanionRefusal, Owned, Pay, Script, Stance,
};
use shared::id::Id;
use shared::protocol::CharacterId;

use super::fab::{stance_items, stance_key, stance_of_key};
use super::input::{ask_of, dismiss_question};
use super::markup::{NAMING, PANEL};
use super::naming::Naming;
use super::read::take;
use super::show::{may_place, script_words, what};
use crate::common::FabState;
use crate::common::companions::{OwnCompanions, stance_value};
use crate::dom::UiValue;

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
    naming.forget();
    assert!(!naming.heard && naming.waiting.is_empty());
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
fn rows_say_what_each_is_and_a_hirelings_script() {
    let mut pet = owned(5, false);
    assert_eq!(what(&pet), "Pet");
    pet.with_you = false;
    assert_eq!(what(&pet), "Pet, at the inn");
    assert_eq!(script_words(&pet), "");
    let mut hireling = owned(6, true);
    assert_eq!(script_words(&hireling), "Script: its own");
    hireling.companion.script = Some(Script::Archer);
    assert_eq!(script_words(&hireling), "Script: Archer");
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
}
