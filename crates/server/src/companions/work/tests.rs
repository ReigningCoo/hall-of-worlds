//! Hirelings working for their owner: repairing at the inn, mending their
//! owner's sword beside them, cooking a recipe shown to them, and pets
//! refused.

use shared::companion::{CompanionKind, CompanionNews, CompanionRefusal, Task, Work, Worked};
use shared::cooking::{Recipe, RecipeInput, RecipeStep, Source, Tool, Wanted};
use shared::creature::CreatureKind;
use shared::durability::{Condition, FULL};
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::ItemForm;
use shared::livestock::Livestock;
use shared::potion::{BottleForm, Liquid, Water};
use shared::rng::Seed;

use super::{ask_work, work_for_owner};
use crate::companions::tests::{kept, told};
use crate::companions::{Rolled, give};
use crate::connections::tests::TestClient;

/// A player in a castle with a hireling given `kind`.
pub(super) fn with(kind: CompanionKind) -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(11));
    let given = (rolled, kind, "Tom".to_owned());
    give(&mut test.client, &test.world, given, None).expect("given");
    kept(&mut test);
    let id = test.client.companions.kept[0].save.companion.id;
    (test, id)
}

pub(super) fn hand(test: &mut TestClient, item: Item) {
    let gear = (test.client.companions.kept[0].save.gear.as_mut()).expect("gear");
    gear.give(item, StackLimits::default(), &mut crate::ids::new_id)
        .expect("room");
}

fn dull_sword() -> Item {
    let mut sword = Item::new(Id::for_test(80), ItemKind::Sword);
    sword.condition = Condition::new(4_000, FULL);
    sword
}

/// Its work begun, then landed a long while later.
pub(super) fn work_through(test: &mut TestClient) -> Vec<CompanionNews> {
    let tick = test.world.action_clock.ticks();
    work_for_owner(&mut test.client, &mut test.world, tick);
    work_for_owner(&mut test.client, &mut test.world, tick + 100_000);
    let answers: Vec<_> = std::iter::from_fn(|| test.end.receive().unwrap()).collect();
    told(&answers)
}

#[test]
fn kept_at_the_inn_it_sharpens_its_own_sword_when_asked() {
    let (mut test, id) = with(CompanionKind::Hireling);
    test.client.companions.kept[0].save.at_inn = true;
    kept(&mut test);
    hand(&mut test, dull_sword());
    hand(&mut test, Item::new(Id::for_test(81), ItemKind::Whetstone));
    let work = Work {
        at: None,
        task: Task::Repair { item: None },
    };
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, work), Ok(id));
    let news = work_through(&mut test);
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    assert!(gear.find(Id::for_test(80)).unwrap().condition.now > 4_000);
    let repaired = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Repaired { yours: false, .. },
                ..
            }
        )
    };
    assert!(news.iter().any(repaired));
    assert!(test.client.companions.kept[0].work.is_none(), "done");
}

#[test]
fn beside_its_owner_it_mends_the_owners_sword_and_hands_it_back() {
    let (mut test, id) = with(CompanionKind::Hireling);
    // Beside its owner its things are its mob's.
    let (place, _) = test.world.escortee_at(id).expect("beside them");
    let whetstone = Item::new(Id::for_test(81), ItemKind::Whetstone);
    let handed = test.world.change_companion_gear(place, id, |gear| {
        gear.give(whetstone, StackLimits::default(), &mut crate::ids::new_id)
            .map(|_| ())
            .map_err(|_| ())
    });
    assert!(matches!(handed, Some(Ok(()))));
    let limits = StackLimits::default();
    (test
        .client
        .inventory
        .give(dull_sword(), limits, &mut crate::ids::new_id))
    .unwrap();
    let work = Work {
        at: None,
        task: Task::Repair {
            item: Some(Id::for_test(80)),
        },
    };
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, work), Ok(id));
    let news = work_through(&mut test);
    let sword = test
        .client
        .inventory
        .find(Id::for_test(80))
        .expect("still theirs");
    assert!(sword.condition.now > 4_000);
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    assert!(gear.find(Id::for_test(80)).is_none(), "handed back");
    let yours = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Repaired { yours: true, .. },
                ..
            }
        )
    };
    assert!(news.iter().any(yours));
}

fn eggs(count: u32) -> Item {
    let hen = Livestock::built_in().get("chicken").unwrap();
    shared::farmyard::new_egg(hen, count, Id::for_test(90), None).unwrap()
}

fn water_bottles(count: u32) -> Item {
    let mut bottle = Item::new(Id::for_test(91), ItemKind::Bottle);
    let water = Some(Liquid::Water(Water::Plain));
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(water, 3)));
    bottle.count = count;
    bottle
}

fn whisked() -> Recipe {
    Recipe {
        rows: 1,
        sources: Vec::new(),
        steps: vec![RecipeStep {
            tool: Tool::Bowl,
            column: 0,
            row: 0,
            height: 1,
            inputs: vec![
                RecipeInput::Food {
                    foods: vec![Wanted::Any(Source::Egg)],
                    count: 2,
                },
                RecipeInput::Water { ml: 200 },
            ],
        }],
    }
}

#[test]
fn it_cooks_a_recipe_its_owner_shows_it_from_what_it_carries() {
    let (mut test, id) = with(CompanionKind::Hireling);
    test.client.companions.kept[0].save.at_inn = true;
    kept(&mut test);
    hand(&mut test, eggs(2));
    hand(&mut test, water_bottles(2));
    hand(&mut test, Item::new(Id::for_test(92), ItemKind::Bowl));
    let task = Task::Cook {
        recipe: whisked(),
        count: 3,
        culture: false,
    };
    let work = Work { at: None, task };
    let world = &mut test.world;
    assert_eq!(ask_work(&mut test.client, world, id, work), Ok(id));
    let news = work_through(&mut test);
    let cooked = |news: &&CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Cooked(_),
                ..
            }
        )
    };
    assert_eq!(news.iter().filter(cooked).count(), 1, "{news:?}");
    let gear = test.client.companions.kept[0].save.gear.as_ref().unwrap();
    assert!(
        !gear
            .items
            .iter()
            .any(|placed| placed.item.kind == ItemKind::Egg)
    );
    // A second run finds no eggs, and it stops.
    let news = work_through(&mut test);
    let ran_out = |news: &CompanionNews| {
        matches!(
            news,
            CompanionNews::Worked {
                worked: Worked::Stopped(_),
                ..
            }
        )
    };
    assert!(news.iter().any(ran_out), "{news:?}");
    assert!(test.client.companions.kept[0].work.is_none());
}

#[test]
fn pets_never_work() {
    let (mut test, id) = with(CompanionKind::Pet);
    let work = Work {
        at: None,
        task: Task::Repair { item: None },
    };
    let world = &mut test.world;
    let asked = ask_work(&mut test.client, world, id, work);
    assert_eq!(asked, Err(CompanionRefusal::NotHireling));
}
