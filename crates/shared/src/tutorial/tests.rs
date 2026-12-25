use super::*;
use crate::lang::{Args, Lang, Language};
use crate::mob::Occupation;

/// Plays every quest to the end by its own deeds, checking each step waits
/// for its deed alone.
#[test]
fn the_chain_runs_in_order_on_its_deeds() {
    let mut book = TutorialBook::default();
    assert_eq!(book.stage(), TutorialStage::Offered(InnQuest::Room));
    assert!(book.read_welcome());
    assert!(!book.read_welcome());
    assert_eq!(book.taken, Some(InnQuest::Room));
    let mut order = vec![InnQuest::Room];
    loop {
        let quest = book.taken.expect("a quest under way");
        let chapter = quest.chapter();
        assert!(!chapter.steps.is_empty(), "{quest:?} has steps");
        for (at, step) in chapter.steps.iter().enumerate() {
            // A later step's deed does nothing yet.
            for later in &chapter.steps[at + 1..] {
                if later.deed != step.deed {
                    assert!(!book.deed(&later.deed), "{quest:?} out of order");
                }
            }
            assert!(!book.deed(&Deed::TalkedTo(Occupation::Cleaner)));
            for _ in 0..step.count {
                assert_eq!(book.step_at(), Some(at));
                assert!(!book.is_ready());
                assert!(book.deed(&step.deed), "{quest:?}: {:?}", step.deed);
            }
        }
        assert!(book.is_ready());
        assert_eq!(book.stage(), TutorialStage::Ready(quest));
        assert!(!book.deed(&chapter.steps[0].deed));
        assert!(book.turn_in(quest));
        match book.offered() {
            Some(next) => {
                assert_eq!(quest.next(), Some(next));
                assert_eq!(book.stage(), TutorialStage::Offered(next));
                assert!(book.take(next));
                order.push(next);
            }
            None => break,
        }
    }
    assert_eq!(order, InnQuest::chain().skip(1).collect::<Vec<_>>());
    assert_eq!(book.stage(), TutorialStage::Finished);
    assert_eq!(book.done.len(), InnQuest::chain().count());
}

#[test]
fn only_the_offered_quest_is_taken_and_one_at_a_time() {
    let mut book = TutorialBook::default();
    assert!(!book.take(InnQuest::Welcome));
    assert!(!book.take(InnQuest::Cooking));
    // A character made before the note is offered the first quest.
    assert!(book.take(InnQuest::Room));
    assert_eq!(book.offered(), None);
    assert!(!book.take(InnQuest::Room));
    // Reading the note later takes nothing more.
    assert!(book.read_welcome());
    assert_eq!(book.taken, Some(InnQuest::Room));
}

#[test]
fn handing_in_needs_every_step_and_abandoning_starts_again() {
    let mut book = TutorialBook::default();
    book.read_welcome();
    assert!(book.deed(&Deed::TookFromChest));
    assert!(!book.turn_in(InnQuest::Room));
    assert!(!book.abandon(InnQuest::Cooking));
    assert!(book.abandon(InnQuest::Room));
    assert_eq!(book.offered(), Some(InnQuest::Room));
    assert!(book.take(InnQuest::Room));
    assert_eq!(book.counts, vec![0]);
}

#[test]
fn deeds_name_their_dish_and_have_keys() {
    let cooked = Deed::Cooked(TUTORIAL_DISH.to_string());
    assert_eq!(cooked.dish(), Some(TUTORIAL_DISH));
    assert_eq!(Deed::Bought.dish(), None);
    assert!(crate::cooking::dish_recipe(TUTORIAL_DISH).is_some());
}

#[test]
fn gifts_and_handouts() {
    let room = InnQuest::Room.chapter();
    let kinds: Vec<_> = room.chest.iter().map(Gift::kind).collect();
    assert_eq!(
        kinds,
        [
            crate::item::ItemKind::Belt,
            crate::item::ItemKind::Keyring,
            crate::item::ItemKind::Pouch,
            crate::item::ItemKind::Candles,
        ]
    );
    assert_eq!(room.steps[0].count, room.chest.len() as u32);
    let cooking = InnQuest::Cooking.chapter();
    let handout = cooking.handout.expect("the cook's eggs");
    assert_eq!(handout.by, Occupation::Cook);
    // Egg Drop Soup's recipe: 4 eggs and 410 ml of water.
    assert_eq!(handout.gifts[0], Gift::Eggs(4));
    assert_eq!(handout.gifts[1], Gift::Water(5));
    assert_eq!(handout.gifts[1].kind(), crate::item::ItemKind::Bottle);
    assert_eq!(
        InnQuest::Hall.chapter().reward,
        vec![Gift::Item(crate::item::ItemKind::HerbPouch)]
    );
    assert_eq!(InnQuest::GivenSpell.chapter().spell, Some(given_spell()));
    for quest in InnQuest::ALL {
        assert_eq!(quest.chapter().giver, Occupation::Innkeeper);
    }
}

#[test]
fn the_given_spell_is_allowed_with_no_skills_and_has_no_where() {
    let spell = given_spell();
    assert!(spell.first_where().is_none());
    assert_eq!(crate::spell::check(&spell, None), Ok(()));
}

#[test]
fn old_saves_load_an_empty_book() {
    let book: TutorialBook = ron::from_str("()").expect("loads");
    assert_eq!(book, TutorialBook::default());
}

#[test]
fn every_quest_and_step_has_words() {
    let lang = Lang::new(Language::English);
    for quest in InnQuest::ALL {
        for part in ["title", "offer", "under-way", "done"] {
            let id = format!("inn-quest-{}-{part}", quest.key());
            assert!(lang.has(&id), "{id}");
        }
        for step in quest.chapter().steps {
            let id = format!("inn-step-{}", step.deed.key());
            let args = Args::new()
                .text("dish", "Boiled Egg")
                .count("done", 0)
                .count("count", step.count as i64);
            assert!(lang.render(&id, &args).is_ok(), "{id}");
        }
    }
    for occupation in Occupation::ALL {
        assert!(lang.has(&format!("inn-step-{}", Deed::TalkedTo(occupation).key())));
    }
}

#[test]
fn the_cook_gives_what_the_recipe_asks() {
    use crate::cooking::{
        DishName, Dishes, Ingredients, RecipeInput, dish_recipe, makes, usual_food,
    };
    let gifts = InnQuest::Cooking.chapter().handout.unwrap().gifts;
    let given = |kind| -> u32 {
        (gifts.iter().filter(|gift| gift.kind() == kind))
            .map(Gift::count)
            .sum()
    };
    let eggs = given(crate::item::ItemKind::Egg);
    let water = given(crate::item::ItemKind::Bottle) * crate::pour::BOTTLE_ML;
    let (ingredients, dishes) = (Ingredients::built_in(), Dishes::built_in());
    let mut recipe = dish_recipe(TUTORIAL_DISH).expect("a recipe").clone();
    for input in recipe.steps.iter_mut().flat_map(|step| &mut step.inputs) {
        match input {
            RecipeInput::Food { foods, count } => {
                let usual = usual_food(&foods[0], ingredients).expect("a food");
                assert_eq!(usual.0, crate::cooking::Source::Egg);
                assert_eq!(*count, eggs);
            }
            RecipeInput::Water { ml } => {
                assert!(*ml <= water, "{ml} ml asked, {water} ml given");
                *ml = water;
            }
            RecipeInput::Liquid { .. } | RecipeInput::Weighed { .. } => {
                panic!("no milk, honey or meat is given")
            }
        }
    }
    // Every bottle poured in still makes the soup.
    let made = makes(&recipe, ingredients, dishes);
    assert_eq!(made, Some(DishName::Real(TUTORIAL_DISH.to_owned())));
}

#[test]
fn the_storys_quest_stands_beside_the_chain() {
    let story = InnQuest::BrokenGates;
    let mut book = TutorialBook::default();
    book.read_welcome();
    assert!(!book.begin_story(InnQuest::Hall), "one of the chain's");
    assert!(book.begin_story(story));
    assert!(!book.begin_story(story), "under way");
    // He talks of it first, with the chain's as it was.
    assert_eq!(book.stage(), TutorialStage::Ready(story));
    assert_eq!(book.taken, Some(InnQuest::Room));
    assert!(book.deed(&Deed::TookFromChest));
    assert!(!book.can_turn_in(InnQuest::Room));
    assert!(book.can_turn_in(story) && book.turn_in(story));
    assert_eq!(book.stage(), TutorialStage::UnderWay(InnQuest::Room));
    assert!(!book.begin_story(story), "done");
    assert_eq!(InnQuest::Wild.next(), None);
    // Never offered: someone past the whole chain has nothing from him.
    let done = InnQuest::chain().collect();
    let mut book = TutorialBook {
        done,
        ..TutorialBook::default()
    };
    assert_eq!(book.stage(), TutorialStage::Finished);
    assert!(book.begin_story(story));
}
