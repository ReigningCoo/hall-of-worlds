//! Things let go of on one's own companions (companions' home plan PR 7):
//! a pet eats food it eats, a hireling eats, drinks, reads recipe scrolls
//! into its own recipe book and learns spell scrolls; refused, nothing moves.

use shared::companion::{CompanionAsk, CompanionKind, CompanionNews, CompanionRefusal, Job};
use shared::creature::CreatureKind;
use shared::fruit::{APPLE, Fruits};
use shared::herb::Stat;
use shared::id::Id;
use shared::item::{Item, ItemKind, StackLimits};
use shared::item_form::ItemForm;
use shared::livestock::Livestock;
use shared::potion::{BottleForm, Contents, Dose, Liquid};
use shared::protocol::ClientMessage;
use shared::rng::Seed;

use super::tests::{kept, mob, told, with_wolf};
use super::{Rolled, give};
use crate::connections::tests::TestClient;

fn with_hireling() -> (TestClient, Id) {
    let mut test = TestClient::new();
    test.enter_a_castle();
    let rolled = Rolled::new(CreatureKind::Human, Seed::new(9));
    let given = (rolled, CompanionKind::Hireling, "Mae".to_owned());
    let id = give(&mut test.client, &test.world, given, None).expect("given");
    for kept in &mut test.client.companions.kept {
        kept.save.companion.job = Some(Job::Healer);
    }
    kept(&mut test);
    (test, id)
}

fn carry(test: &mut TestClient, item: Item) -> Id {
    let id = item.id;
    let stand_ins = &mut shared::id::stand_ins();
    (test.client.inventory)
        .give(item, StackLimits::NONE, stand_ins)
        .expect("room for it");
    id
}

fn apples(count: u32) -> Item {
    let def = Fruits::built_in().get(APPLE).expect("the apple");
    shared::fruit::new_item(def, count, Id::for_test(700), None)
}

fn eggs(count: u32) -> Item {
    let hen = Livestock::built_in().get("chicken").unwrap();
    shared::farmyard::new_egg(hen, count, Id::for_test(701), None).unwrap()
}

fn potion() -> Item {
    let doses = [Dose {
        stat: Stat::Health,
        step: 6,
    }];
    let liquid = Liquid::Potion(Contents::new(doses));
    let mut bottle = Item::new(Id::for_test(702), ItemKind::Bottle);
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(Some(liquid), 0)));
    bottle
}

fn count(test: &TestClient, id: Id) -> u32 {
    test.client.inventory.find(id).map_or(0, |item| item.count)
}

fn ask(test: &mut TestClient, who: Id, item: Id) -> Vec<CompanionNews> {
    let ask = CompanionAsk::Give { who, item };
    told(&test.send(&[ClientMessage::Companion(ask)]))
}

#[test]
fn a_pet_eats_food_it_eats_and_is_healed() {
    let (mut test, id) = with_wolf();
    let egg = carry(&mut test, eggs(3));
    assert!(
        ask(&mut test, id, egg)
            .iter()
            .all(|news| !matches!(news, CompanionNews::Refused(_)))
    );
    assert_eq!(count(&test, egg), 2, "one eaten");
    assert!(mob(&test, id).unwrap().fed_health() > 0);
}

#[test]
fn a_pet_wont_take_what_it_doesnt_eat_and_nothing_moves() {
    let (mut test, id) = with_wolf();
    let apple = carry(&mut test, apples(2));
    let news = ask(&mut test, id, apple);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::WontEat)));
    assert_eq!(count(&test, apple), 2);
    let bottle = carry(&mut test, potion());
    let news = ask(&mut test, id, bottle);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::WontEat)));
    assert_eq!(count(&test, bottle), 1);
}

#[test]
fn a_hireling_eats_and_drinks_getting_the_bottle_back_empty() {
    let (mut test, id) = with_hireling();
    let apple = carry(&mut test, apples(2));
    assert!(
        ask(&mut test, id, apple)
            .iter()
            .all(|news| !matches!(news, CompanionNews::Refused(_)))
    );
    assert_eq!(count(&test, apple), 1);
    assert!(mob(&test, id).unwrap().fed_health() > 0);
    let bottle = carry(&mut test, potion());
    let news = ask(&mut test, id, bottle);
    assert!(
        news.iter()
            .all(|news| !matches!(news, CompanionNews::Refused(_))),
        "{news:?}"
    );
    let empty = test
        .client
        .inventory
        .clone()
        .spilled()
        .into_iter()
        .any(|item| {
            item.kind == ItemKind::Bottle && item.bottle().is_some_and(|b| b.liquid.is_none())
        });
    assert!(empty, "the empty bottle comes back");
    // Another straight after waits for its cooldown.
    let again = carry(
        &mut test,
        Item {
            id: Id::for_test(703),
            ..potion()
        },
    );
    let news = ask(&mut test, id, again);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::StillCooling)));
    assert_eq!(count(&test, again), 1);
}

#[test]
fn a_hireling_reads_a_recipe_once_into_its_own_book() {
    let (mut test, id) = with_hireling();
    let form = shared::recipe::dev_recipe(None, Seed::new(3)).expect("a recipe");
    let scroll = shared::recipe::new_item(form, 2, Id::for_test(704), None);
    let scroll = carry(&mut test, scroll);
    assert!(
        ask(&mut test, id, scroll)
            .iter()
            .all(|news| !matches!(news, CompanionNews::Refused(_)))
    );
    assert_eq!(count(&test, scroll), 1);
    assert!(!test.client.companions.kept[0].save.recipes.is_empty());
    let news = ask(&mut test, id, scroll);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::KnowsRecipe)));
    assert_eq!(count(&test, scroll), 1);
}

#[test]
fn a_hireling_learns_a_spell_scroll_into_its_spellbook() {
    let (mut test, id) = with_hireling();
    let before = test.client.companions.kept[0]
        .save
        .spellbook
        .clone()
        .unwrap_or_default();
    let unknown = (0..64)
        .map(|n| shared::spell_scroll::rolled_scroll(Seed::new(n)))
        .find(|form| !before.iter().any(|kept| kept.spell == form.spell))
        .expect("a beginner spell it hasn't");
    let scroll = shared::spell_scroll::new_item(unknown, 2, Id::for_test(705), None);
    let scroll = carry(&mut test, scroll);
    let news = ask(&mut test, id, scroll);
    assert!(
        news.iter()
            .all(|news| !matches!(news, CompanionNews::Refused(_))),
        "{news:?}"
    );
    assert_eq!(count(&test, scroll), 1);
    let after = test.client.companions.kept[0]
        .save
        .spellbook
        .clone()
        .unwrap();
    assert!(after.iter().count() > before.iter().count());
    let news = ask(&mut test, id, scroll);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::KnowsSpell)));
    assert_eq!(count(&test, scroll), 1);
}

#[test]
fn a_companion_out_of_reach_takes_nothing() {
    let (mut test, id) = with_hireling();
    let apple = carry(&mut test, apples(2));
    for population in test.world.populations.0.values_mut() {
        for hireling in population.mobs.iter_mut().filter(|mob| mob.id == id) {
            hireling.position.0 += 10;
        }
    }
    let news = ask(&mut test, id, apple);
    assert!(news.contains(&CompanionNews::Refused(CompanionRefusal::TooFar)));
    assert_eq!(count(&test, apple), 2);
}
