use shared::cooking::{Ingredients, dish_recipe};
use shared::facing::Heading;
use shared::furniture::Held;
use shared::id::Id;
use shared::inn::spots;
use shared::item::ItemKind;
use shared::mob::Occupation;
use shared::protocol::{
    BenchAsk, ClientMessage, InnAsk, InnNews, InnOfferState, Marker, QuestAsk, QuestNews,
    QuestRefusal, ServerMessage, Tutorial,
};
use shared::quest::QuestKind;
use shared::tutorial::{Deed, InnQuest, TUTORIAL_DISH, TutorialBook, Whose, given_spell};

use super::chest::own_chest;
use crate::connections::tests::TestClient;
use crate::storage::{SiteId, TutorialSave};

pub(super) fn inn_news(answers: &[ServerMessage]) -> Vec<InnNews> {
    (answers.iter())
        .filter_map(|answer| match answer {
            ServerMessage::Quest(QuestNews::Inn(news)) => Some(news.clone()),
            _ => None,
        })
        .collect()
}

fn ask(test: &mut TestClient, ask: InnAsk) -> Vec<InnNews> {
    inn_news(&test.send(&[ClientMessage::Quest(QuestAsk::Inn(ask))]))
}

fn book(test: &TestClient) -> &TutorialBook {
    &test.client.inn.tutorial.saved.book
}

/// The book with every quest before `quest` done and `quest` taken.
pub(super) fn at(test: &mut TestClient, quest: InnQuest) {
    let mut book = TutorialBook {
        done: vec![InnQuest::Welcome],
        ..TutorialBook::default()
    };
    while book.offered() != Some(quest) {
        let next = book.offered().expect("before it in the chain");
        book.done.push(next);
    }
    assert!(book.take(quest));
    test.client.inn.tutorial.saved.book = book;
}

/// What lies in the player's own chest: in the home world's copy while in
/// the inn, else as saved with them.
fn in_own_chest(test: &mut TestClient) -> Vec<ItemKind> {
    let at = own_chest(Default::default()).expect("the open tier's chest");
    let id = SiteId::InnRoom(test.client.character_id.unwrap());
    let stored = match test.world.own_room(id) {
        Some(kept) => kept.stores.get(&at).cloned(),
        None => test.client.inn.room.stores.get(&at).cloned(),
    };
    stored.map_or_else(Vec::new, |stored| {
        stored.items().map(|item| item.kind).collect()
    })
}

/// Into the inn, up the stairs and before their own chest, facing it.
fn before_own_chest(test: &mut TestClient) {
    test.send(&[ClientMessage::DevToInn]);
    let (x, y) = spots::STAIRS;
    test.send(&[ClientMessage::DevTeleport { x, y }, ClientMessage::Up]);
    let chest = own_chest(Default::default()).unwrap();
    test.send(&[
        ClientMessage::DevTeleport {
            x: chest.0,
            y: chest.1 + 1,
        },
        ClientMessage::Face(Heading::NORTH),
    ]);
}

/// Mob of `occupation` on the player's floor of the inn (everyone's).
pub(super) fn folk(test: &TestClient, occupation: Occupation) -> Option<(Id, (i64, i64))> {
    let visit = test.client.visit.as_ref()?;
    let population = test.world.populations.0.get(&visit.population())?;
    (population.mobs.iter())
        .filter(|mob| mob.seen_by.is_none())
        .find(|mob| {
            mob.title
                .as_ref()
                .is_some_and(|t| t.occupation == occupation)
        })
        .map(|mob| (mob.id, mob.position))
}

/// Downstairs in an instance, its folk about.
pub(super) fn downstairs() -> TestClient {
    let mut test = TestClient::new();
    test.send(&[ClientMessage::DevToInn]);
    for _ in 0..10 {
        test.world.action_clock.advance(1);
        crate::entities::run_mobs(std::slice::from_mut(&mut test.client), &mut test.world);
    }
    test
}

/// Teleports beside one of the folk of `occupation`: their id.
fn beside(test: &mut TestClient, occupation: Occupation) -> Id {
    let (id, (x, y)) = folk(test, occupation).expect("one of them about");
    test.send(&[ClientMessage::DevTeleport { x: x + 1, y }]);
    id
}

/// How many of `kind` the player carries.
fn carried(test: &TestClient, kind: ItemKind) -> u32 {
    (test.client.inventory.items.iter())
        .filter(|placed| placed.item.kind == kind)
        .map(|placed| placed.item.count())
        .sum()
}

#[test]
fn an_old_save_loads_an_empty_tutorial() {
    let empty: TutorialSave = ron::from_str("()").unwrap();
    assert!(empty.is_default());
    let mut save = TutorialSave::default();
    save.book.read_welcome();
    save.chest_filled = true;
    let text = ron::to_string(&save).unwrap();
    assert_eq!(ron::from_str::<TutorialSave>(&text).unwrap(), save);
}

#[test]
fn reading_the_welcome_takes_the_room_quest_and_fills_the_chest_once() {
    let mut test = TestClient::new();
    let news = inn_news(&test.send(&[ClientMessage::TutorialRead(Tutorial::WayInn)]));
    assert_eq!(book(&test).taken, Some(InnQuest::Room));
    assert!(news.iter().any(|news| matches!(news, InnNews::Book { .. })));
    let chest = in_own_chest(&mut test);
    let wanted = [
        ItemKind::Belt,
        ItemKind::Keyring,
        ItemKind::Pouch,
        ItemKind::Candles,
    ];
    assert_eq!(chest.len(), wanted.len());
    assert!(wanted.iter().all(|kind| chest.contains(kind)));
    // Given up and taken again: nothing more in the chest.
    ask(&mut test, InnAsk::Abandon(InnQuest::Room));
    assert_eq!(book(&test).taken, None);
    assert!(super::accept::accept(
        &mut test.client,
        &mut test.world,
        InnQuest::Room,
        false
    ));
    assert_eq!(book(&test).taken, Some(InnQuest::Room));
    assert_eq!(in_own_chest(&mut test).len(), 4);
}

#[test]
fn taking_from_the_own_chest_counts_and_garrick_takes_it_back() {
    let mut test = TestClient::new();
    before_own_chest(&mut test);
    test.send(&[ClientMessage::TutorialRead(Tutorial::WayInn)]);
    let chest = own_chest(Default::default()).unwrap();
    let ids: Vec<Id> = {
        let visit = test.client.visit.as_ref().unwrap();
        let here = visit.held_at(chest.0, chest.1).expect("the chest");
        match crate::sites::settle_held(&mut test.world, here.key, here.holder, 15) {
            Held::Store(stored) => stored.items().map(|item| item.id).collect(),
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(ids.len(), 4);
    for item in ids {
        test.send(&[ClientMessage::Bench(BenchAsk::Take {
            bench: chest,
            on_top: false,
            item,
        })]);
    }
    assert!(book(&test).is_ready());
    // Not beside Garrick: nothing happens.
    ask(&mut test, InnAsk::TurnIn(InnQuest::Room));
    assert_eq!(book(&test).taken, Some(InnQuest::Room));
    assert!(super::turn_in::turn_in(
        &mut test.client,
        &mut test.world,
        InnQuest::Room,
        false
    ));
    assert!(book(&test).is_done(InnQuest::Room));
    assert_eq!(book(&test).offered(), Some(InnQuest::Cooking));
}

#[test]
fn garrick_has_a_marker_and_gives_his_quest_beside_him() {
    let mut test = downstairs();
    let (garrick, _) = folk(&test, Occupation::Innkeeper).expect("Garrick about");
    let mut followed = Vec::new();
    let answers = {
        super::follow_tutorial(std::slice::from_mut(&mut test.client), &mut test.world);
        test.send(&[])
    };
    followed.extend(inn_news(&answers));
    let marker = Marker::Available(QuestKind::Normal);
    assert!(followed.contains(&InnNews::Markers(vec![(garrick, marker)])));
    // Too far off to take it.
    ask(&mut test, InnAsk::Accept(InnQuest::Room));
    assert_eq!(book(&test).taken, None);
    let id = beside(&mut test, Occupation::Innkeeper);
    let talk = ask(&mut test, InnAsk::Talk { mob: id });
    let offered = talk.iter().find_map(|news| match news {
        InnNews::Talk { offer, .. } => *offer,
        _ => None,
    });
    let offered = offered.expect("Garrick has a quest");
    assert_eq!(offered.quest, InnQuest::Room);
    assert_eq!(offered.state, InnOfferState::Available);
    ask(&mut test, InnAsk::Accept(InnQuest::Room));
    assert_eq!(book(&test).taken, Some(InnQuest::Room));
    assert_eq!(in_own_chest(&mut test).len(), 4);
}

#[test]
fn the_cook_hands_over_eggs_water_and_a_scroll() {
    let mut test = downstairs();
    at(&mut test, InnQuest::Cooking);
    let cook = beside(&mut test, Occupation::Cook);
    ask(&mut test, InnAsk::Talk { mob: cook });
    assert_eq!(book(&test).counts, [1, 0, 0, 0]);
    assert_eq!(carried(&test, ItemKind::Egg), 4);
    assert_eq!(carried(&test, ItemKind::Bottle), 5);
    assert_eq!(carried(&test, ItemKind::Recipe), 1);
    // All the recipe asks for is there: the bottles hold water.
    let recipe = dish_recipe(TUTORIAL_DISH).expect("a recipe");
    for input in recipe.steps.iter().flat_map(|step| &step.inputs) {
        let inventory = &test.client.inventory;
        assert!(
            inventory.has_recipe_input(input, Ingredients::built_in()),
            "{input:?}"
        );
    }
    // Talking again gives nothing more.
    ask(&mut test, InnAsk::Talk { mob: cook });
    assert_eq!(carried(&test, ItemKind::Egg), 4);
}

#[test]
fn the_cook_gives_only_the_recipe_when_the_quest_is_taken_again() {
    let mut test = downstairs();
    at(&mut test, InnQuest::Cooking);
    let cook = beside(&mut test, Occupation::Cook);
    ask(&mut test, InnAsk::Talk { mob: cook });
    ask(&mut test, InnAsk::Abandon(InnQuest::Cooking));
    assert!(test.client.inn.tutorial.saved.book.take(InnQuest::Cooking));
    ask(&mut test, InnAsk::Talk { mob: cook });
    assert_eq!(carried(&test, ItemKind::Egg), 4);
    assert_eq!(carried(&test, ItemKind::Bottle), 5);
    assert_eq!(carried(&test, ItemKind::Recipe), 1);
    // Told it, with no scroll to take out of the book, and on to cooking.
    let form = shared::recipe::RecipeForm::cooking(TUTORIAL_DISH);
    assert!(test.client.sheet.book.knows(&form));
    assert_eq!(book(&test).counts, [1, 1, 0, 0]);
}

#[test]
fn the_given_spell_is_written_on_taking_it_and_casting_it_counts() {
    let mut test = TestClient::new();
    at(&mut test, InnQuest::Ale);
    test.client.inn.tutorial.saved.book.counts = vec![1, 1, 1];
    assert!(super::turn_in::turn_in(
        &mut test.client,
        &mut test.world,
        InnQuest::Ale,
        false
    ));
    assert!(super::accept::accept(
        &mut test.client,
        &mut test.world,
        InnQuest::GivenSpell,
        false
    ));
    assert!(test.client.sheet.spellbook.knows(&given_spell()));
    // One of their own doesn't count for it.
    super::deed(&mut test.client, Deed::Cast(Whose::Own));
    assert!(!book(&test).is_ready());
    super::deed(&mut test.client, Deed::Cast(Whose::Given));
    assert!(book(&test).is_ready());
}

#[test]
fn rewards_are_given_on_handing_in_and_kept_for_want_of_room() {
    let mut test = TestClient::new();
    at(&mut test, InnQuest::Wild);
    let refused = ask(&mut test, InnAsk::TurnIn(InnQuest::Wild));
    assert!(refused.is_empty(), "away from Garrick: nothing said");
    assert!(super::turn_in::turn_in(
        &mut test.client,
        &mut test.world,
        InnQuest::Wild,
        false
    ));
    assert_eq!(book(&test).taken, Some(InnQuest::Wild), "not ready yet");
    super::deed(&mut test.client, Deed::Picked);
    // Nowhere to put a mortar: kept, still ready.
    let kept = test.client.inventory.clone();
    test.client.inventory.size = (0, 0);
    test.client.inventory.own_cells = Some(0);
    test.send(&[]);
    assert!(super::turn_in::turn_in(
        &mut test.client,
        &mut test.world,
        InnQuest::Wild,
        false
    ));
    let news = inn_news(&test.send(&[]));
    let why = QuestRefusal::NoRoom;
    assert!(news.contains(&InnNews::Refused {
        quest: InnQuest::Wild,
        why
    }));
    assert_eq!(book(&test).taken, Some(InnQuest::Wild));
    test.client.inventory = kept;
    assert!(super::turn_in::turn_in(
        &mut test.client,
        &mut test.world,
        InnQuest::Wild,
        false
    ));
    assert!(book(&test).is_done(InnQuest::Wild));
    assert_eq!(carried(&test, ItemKind::MortarAndPestle), 1);
}

/// The markers told by the latest `follow_tutorial`.
fn markers_now(test: &mut TestClient) -> Vec<(Id, Marker)> {
    super::follow_tutorial(std::slice::from_mut(&mut test.client), &mut test.world);
    test.send(&[]);
    test.client.inn.tutorial.markers.clone()
}

#[test]
fn the_cook_and_barkeeps_are_marked_while_a_step_waits_on_them() {
    let mut test = downstairs();
    let ready = Marker::Ready(QuestKind::Normal);
    let (cook, _) = folk(&test, Occupation::Cook).expect("a cook about");
    let (barkeep, _) = folk(&test, Occupation::Barkeep).expect("a barkeep about");
    at(&mut test, InnQuest::Cooking);
    let markers = markers_now(&mut test);
    assert!(markers.contains(&(cook, ready)));
    assert!(!markers.iter().any(|(id, _)| *id == barkeep));
    // Talked to: the cook's marker goes.
    test.client
        .inn
        .tutorial
        .saved
        .book
        .deed(&Deed::TalkedTo(Occupation::Cook));
    assert!(!markers_now(&mut test).iter().any(|(id, _)| *id == cook));
    // The ale: barkeeps to talk to, then to buy from, then none.
    at(&mut test, InnQuest::Ale);
    assert!(markers_now(&mut test).contains(&(barkeep, ready)));
    test.client
        .inn
        .tutorial
        .saved
        .book
        .deed(&Deed::TalkedTo(Occupation::Barkeep));
    assert!(markers_now(&mut test).contains(&(barkeep, ready)));
    test.client.inn.tutorial.saved.book.deed(&Deed::Bought);
    assert!(!markers_now(&mut test).iter().any(|(id, _)| *id == barkeep));
}
