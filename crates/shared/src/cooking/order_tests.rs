//! A cooking order checked against what is carried and the kitchen, how long
//! a run takes, and liquids drawn.

use super::*;
use crate::crafting_bench::town_tools;
use crate::id::Id;
use crate::item::{Inventory, Item, ItemKind, StackLimits};
use crate::item_form::ItemForm;
use crate::livestock::Livestock;
use crate::potion::{BottleForm, Liquid, Water};
use crate::pour::Held;
use crate::vessel::{VesselForm, VesselKind};

fn carrying(items: Vec<Item>) -> Inventory {
    let mut inventory = Inventory::default();
    let stand_ins = &mut crate::id::stand_ins();
    for item in items {
        (inventory.give(item, StackLimits::default(), stand_ins)).unwrap();
    }
    inventory
}

fn eggs(count: u32) -> Item {
    let hen = Livestock::built_in().get("chicken").unwrap();
    crate::farmyard::new_egg(hen, count, Id::for_test(1), None).unwrap()
}

fn jug(ml: u32) -> Item {
    let mut jug = Item::new(Id::for_test(2), ItemKind::Vessel);
    let form = VesselForm::new(VesselKind::Jug).holding(Some(Liquid::Water(Water::Plain)), ml);
    jug.form = Some(ItemForm::Vessel(form));
    jug
}

fn bottles(count: u32) -> Item {
    let mut bottle = Item::new(Id::for_test(3), ItemKind::Bottle);
    let water = Some(Liquid::Water(Water::Plain));
    bottle.form = Some(ItemForm::Bottle(BottleForm::new(water, 3)));
    bottle.count = count;
    bottle
}

fn order(tool: Tool, inputs: Vec<OrderInput>) -> CookOrder {
    CookOrder {
        bench: None,
        rows: 1,
        sources: Vec::new(),
        steps: vec![OrderStep {
            tool,
            column: 0,
            row: 0,
            height: 1,
            inputs,
        }],
        culture: None,
        count: 1,
    }
}

fn town() -> Kitchen<'static> {
    Kitchen {
        heat: Heat::Hearth,
        oven: true,
        tools: town_tools(),
        storage: &[],
        water_faced: false,
    }
}

fn check(
    carried: &Inventory,
    order: &CookOrder,
    kitchen: Kitchen,
) -> Result<Checked, OrderRefused> {
    let skills = CookingSkills::default();
    carried.check_cooking(
        order,
        kitchen,
        Ingredients::built_in(),
        Dishes::built_in(),
        skills,
    )
}

fn egg_in(count: u32) -> OrderInput {
    OrderInput::Food {
        stack: Id::for_test(1),
        count,
    }
}

#[test]
fn an_egg_fries_in_a_towns_pan() {
    let carried = carrying(vec![eggs(2)]);
    let checked = check(&carried, &order(Tool::Pan, vec![egg_in(1)]), town()).unwrap();
    assert_eq!(checked.planned.outputs.len(), 1);
    assert_eq!(checked.planned.heat, Heat::Hearth);
    let Portion::Food { grams, .. } = &checked.planned.outputs[0].portions[0] else {
        panic!("an egg");
    };
    assert_eq!(*grams, carried.find(Id::for_test(1)).unwrap().own_weight());
}

#[test]
fn tools_and_heat_must_be_to_hand() {
    let carried = carrying(vec![eggs(2)]);
    let fry = order(Tool::Pan, vec![egg_in(1)]);
    let cold = Kitchen::default();
    assert_eq!(
        check(&carried, &fry, cold),
        Err(OrderRefused::Tool(Tool::Pan))
    );
    let with_pan = carrying(vec![eggs(2), Item::new(Id::for_test(9), ItemKind::Pan)]);
    let refused = check(&with_pan, &fry, cold);
    assert_eq!(
        refused,
        Err(OrderRefused::Rules(Refused::NoHeat { step: 0 }))
    );
    let fire = Kitchen {
        heat: Heat::Fire,
        ..cold
    };
    assert!(check(&with_pan, &fry, fire).is_ok());
    let bake = order(Tool::Oven, vec![egg_in(1)]);
    assert_eq!(
        check(&with_pan, &bake, fire),
        Err(OrderRefused::Tool(Tool::Oven))
    );
    assert!(check(&with_pan, &bake, town()).is_ok());
}

#[test]
fn what_is_used_must_be_carried() {
    let carried = carrying(vec![eggs(2)]);
    let three = order(Tool::Pan, vec![egg_in(3)]);
    assert_eq!(check(&carried, &three, town()), Err(OrderRefused::TooFew));
    let none = order(Tool::Pan, vec![egg_in(0)]);
    assert_eq!(check(&carried, &none, town()), Err(OrderRefused::Food));
    let mut never = order(Tool::Pan, vec![egg_in(1)]);
    never.count = 0;
    assert_eq!(check(&carried, &never, town()), Err(OrderRefused::Count));
}

#[test]
fn water_comes_from_any_source() {
    let carried = carrying(vec![eggs(2), jug(500), bottles(2)]);
    let boil = |inputs: Vec<OrderInput>| order(Tool::Cauldron, [vec![egg_in(1)], inputs].concat());
    let jug_in = |ml| OrderInput::Liquid {
        stack: Id::for_test(2),
        ml,
    };
    let bottle_in = |ml| OrderInput::Liquid {
        stack: Id::for_test(3),
        ml,
    };
    assert!(check(&carried, &boil(vec![jug_in(300)]), town()).is_ok());
    let too_much = boil(vec![jug_in(300), jug_in(300)]);
    assert_eq!(
        check(&carried, &too_much, town()),
        Err(OrderRefused::TooFew)
    );
    assert!(check(&carried, &boil(vec![bottle_in(200)]), town()).is_ok());
    assert_eq!(
        check(&carried, &boil(vec![bottle_in(300)]), town()),
        Err(OrderRefused::TooFew)
    );
    assert_eq!(
        check(&carried, &boil(vec![bottle_in(50)]), town()),
        Err(OrderRefused::Liquid)
    );
    let faced = boil(vec![OrderInput::WaterFaced { ml: 400 }]);
    assert_eq!(
        check(&carried, &faced, town()),
        Err(OrderRefused::NoWaterFaced)
    );
    let at_water = Kitchen {
        water_faced: true,
        ..town()
    };
    assert!(check(&carried, &faced, at_water).is_ok());
    let sea = OrderInput::WaterFaced { ml: u32::MAX };
    assert_eq!(
        check(&carried, &boil(vec![sea.clone()]), at_water),
        Err(OrderRefused::Liquid)
    );
    // The water faced goes in once a step.
    assert_eq!(
        check(&carried, &boil(vec![sea.clone(), sea]), at_water),
        Err(OrderRefused::Rules(Refused::TooMuch))
    );
    // What two steps draw counts together.
    let mut twice = boil(vec![OrderInput::WaterFaced { ml: 600_000 }]);
    let mut second = twice.steps[0].clone();
    second.column += 1;
    twice.steps.push(second);
    assert_eq!(check(&carried, &twice, at_water), Err(OrderRefused::Liquid));
}

#[test]
fn amounts_named_twice_add_up_however_large() {
    let carried = carrying(vec![eggs(2), jug(500), bottles(2)]);
    let half = 1 << 31;
    let twice = order(Tool::Pan, vec![egg_in(half), egg_in(half)]);
    assert_eq!(check(&carried, &twice, town()), Err(OrderRefused::TooFew));
    for stack in [Id::for_test(2), Id::for_test(3)] {
        let ml = 4_294_967_200;
        let most = OrderInput::Liquid { stack, ml };
        let rest = OrderInput::Liquid { stack, ml: 100 };
        let twice = order(Tool::Cauldron, vec![egg_in(1), most, rest]);
        assert_eq!(check(&carried, &twice, town()), Err(OrderRefused::TooFew));
    }
}

#[test]
fn liquids_are_drawn_off() {
    let jug = drawn(&jug(500), 300);
    assert_eq!(Held::of(&jug).unwrap().ml, 200);
    let empty = drawn(&jug, 200);
    assert_eq!(Held::of(&empty).unwrap().liquid, None);
    let bottle = drawn(&bottles(1), 100);
    assert_eq!(Held::of(&bottle).unwrap().liquid, None);
}

#[test]
fn a_join_takes_half_again() {
    let skills = CookingSkills::default();
    let mut steps = order(Tool::Cauldron, Vec::new()).steps;
    assert_eq!(run_seconds(&steps, skills), 30);
    steps[0].height = 2;
    assert_eq!(run_seconds(&steps, skills), 45);
    steps.push(OrderStep {
        tool: Tool::Knife,
        column: 1,
        row: 0,
        height: 1,
        inputs: Vec::new(),
    });
    assert_eq!(run_seconds(&steps, skills), 55);
    assert_eq!(heat_seconds(&steps, skills), 45);
}

/// Wheat dough as an intermediate item, id 50.
fn dough() -> Item {
    let flour = Portion::Food {
        source: Source::Vegetable,
        key: "wheat".into(),
        grams: 300,
        quality: None,
    };
    let process = Process {
        rows: 1,
        sources: Vec::new(),
        steps: vec![Step::at(
            Tool::Bowl,
            0,
            0,
            vec![flour, Portion::Water { ml: 150 }],
        )],
        heat: Heat::Cold,
    };
    let ingredients = Ingredients::built_in();
    let skills = CookingSkills::default();
    let planned = plan(&process, ingredients, Dishes::built_in(), skills).unwrap();
    let quality = crate::item::Quality::Common;
    let item = crate::food::food_item(
        &planned.outputs[0],
        quality,
        None,
        ingredients,
        Id::for_test(50),
        None,
    );
    assert_eq!(item.kind, ItemKind::Intermediate);
    item
}

#[test]
fn a_row_starts_from_an_intermediate_carried_or_stored() {
    let mut cut = order(Tool::Knife, Vec::new());
    cut.sources = vec![Some(Id::for_test(50))];
    let nothing = carrying(Vec::new());
    assert_eq!(check(&nothing, &cut, town()), Err(OrderRefused::Source));
    let carried = carrying(vec![dough()]);
    let checked = check(&carried, &cut, town()).unwrap();
    assert!(
        checked.planned.outputs[0]
            .history
            .tools
            .starts_with(&[Tool::Bowl, Tool::Knife])
    );
    let stored = [dough()];
    let range = Kitchen {
        storage: &stored,
        ..town()
    };
    assert!(check(&nothing, &cut, range).is_ok());
}

/// A stored Butter, `Id::for_test(20)`.
fn butter() -> Item {
    let carried = carrying(vec![eggs(1)]);
    let mut form = {
        let checked = check(&carried, &order(Tool::Pan, vec![egg_in(1)]), town()).unwrap();
        let output = &checked.planned.outputs[0];
        crate::food::FoodForm {
            dish: output.dish.clone(),
            portions: output.portions.clone(),
            history: output.history.clone(),
            servings: 1,
            rest: None,
        }
    };
    let rest = crate::food::Rest::Butter;
    form.rest = Some(crate::food::RestClock::new(
        rest,
        crate::item::Quality::Common,
        None,
    ));
    let mut item = Item::new(Id::for_test(20), ItemKind::Intermediate);
    item.form = Some(ItemForm::Food(Box::new(form)));
    item
}

#[test]
fn one_intermediate_starts_one_row() {
    let storage = [butter()];
    let kitchen = Kitchen {
        storage: &storage,
        ..town()
    };
    let id = Some(Id::for_test(20));
    let mut joined = order(Tool::Bowl, Vec::new());
    joined.rows = 2;
    joined.steps[0].height = 2;
    joined.sources = vec![id, id];
    let stored = check(&carrying(Vec::new()), &joined, kitchen);
    assert_eq!(stored, Err(OrderRefused::Source));
    let carried = check(&carrying(vec![butter()]), &joined, town());
    assert_eq!(carried, Err(OrderRefused::Source));
    let mut one = order(Tool::Bowl, Vec::new());
    one.sources = vec![id];
    assert!(check(&carrying(Vec::new()), &one, kitchen).is_ok());
}

#[test]
fn a_recipe_starts_each_row_from_its_own_intermediate() {
    let rest = Some(crate::food::Rest::Butter);
    let step = RecipeStep {
        tool: Tool::Bowl,
        column: 0,
        row: 0,
        height: 2,
        inputs: Vec::new(),
    };
    let recipe = Recipe {
        rows: 2,
        sources: vec![rest, rest],
        steps: vec![step],
    };
    let fill = |storage: &[Item]| {
        let kitchen = Kitchen { storage, ..town() };
        let fill = RecipeFill {
            kitchen,
            bench: None,
            count: 1,
            culture: false,
        };
        carrying(Vec::new()).order_for_recipe(&recipe, fill, Ingredients::built_in())
    };
    assert_eq!(fill(&[butter()]), None, "one can't start both rows");
    let mut other = butter();
    other.id = Id::for_test(21);
    let order = fill(&[butter(), other]).expect("one for each row");
    let ids = [20, 21].map(|n| Some(Id::for_test(n)));
    assert_eq!(order.sources, ids);
}

#[test]
fn a_step_takes_so_many_inputs() {
    let carried = carrying(vec![eggs(20), jug(1000)]);
    let kitchen = Kitchen {
        water_faced: true,
        ..town()
    };
    let too_much = Err(OrderRefused::Rules(Refused::TooMuch));
    let bowl = |inputs| check(&carried, &order(Tool::Bowl, inputs), kitchen);
    assert!(bowl(vec![egg_in(1); MOST_FOODS]).is_ok());
    assert_eq!(bowl(vec![egg_in(1); MOST_FOODS + 1]), too_much);
    let faced = OrderInput::WaterFaced { ml: 10 };
    assert_eq!(bowl(vec![egg_in(1), faced.clone(), faced]), too_much);
    let none = OrderInput::WaterFaced { ml: 0 };
    assert_eq!(bowl(vec![egg_in(1), none]), Err(OrderRefused::Liquid));
}

#[test]
fn a_step_takes_so_much_of_the_water_faced() {
    let carried = carrying(vec![eggs(2)]);
    let kitchen = Kitchen {
        water_faced: true,
        ..town()
    };
    let boil = |ml| {
        let faced = OrderInput::WaterFaced { ml };
        check(
            &carried,
            &order(Tool::Cauldron, vec![egg_in(1), faced]),
            kitchen,
        )
    };
    assert!(boil(MOST_FACED_ML).is_ok());
    assert_eq!(boil(MOST_FACED_ML + 1), Err(OrderRefused::Liquid));
}

/// A goat's heart, in this condition.
fn heart(grams: u32, id: u128, now: u16) -> Item {
    use crate::butchery::{ButcheredForm, Piece};
    use crate::durability::{Condition, FULL};
    let mut item = Item::new(Id::for_test(id), ItemKind::AnimalPart);
    item.quality = Some(crate::item::Quality::Epic);
    item.condition = Condition::new(now, FULL);
    item.form = Some(ItemForm::Butchered(ButcheredForm {
        animal: "goat".to_owned(),
        piece: Piece::Organ("heart".into()),
        name: "Heart".to_owned(),
        grams,
        coat: None,
    }));
    item
}

#[test]
fn each_of_a_stack_goes_in_at_its_own_weight_and_quality() {
    use crate::durability::FULL;
    let fresh = heart(200, 1, FULL);
    let old = heart(250, 4, 1_000);
    let (best, worst) = (fresh.material_quality(), old.material_quality());
    assert_ne!(best, worst);
    let mut stack = fresh.clone();
    stack.put_on(old.clone());
    let stack_id = stack.id;
    let carried = carrying(vec![stack]);
    let used = |inputs: Vec<OrderInput>| -> Vec<(u32, Option<crate::item::Quality>)> {
        let checked = check(&carried, &order(Tool::Pan, inputs), town()).unwrap();
        let portions = checked.planned.outputs[0].portions.iter();
        let foods = portions.filter_map(|portion| match portion {
            Portion::Food { grams, quality, .. } => Some((*grams, *quality)),
            Portion::Water { .. } => None,
        });
        foods.collect()
    };
    let hearts = |count| OrderInput::Food {
        stack: stack_id,
        count,
    };
    assert_eq!(used(vec![hearts(1)]), [(250, worst)], "the oldest first");
    let both = [(250, worst), (200, best)];
    assert_eq!(used(vec![hearts(2)]), both);
    assert_eq!(used(vec![hearts(1), hearts(1)]), both, "named twice");
}

#[test]
fn a_cut_goes_in_by_weight() {
    use crate::durability::FULL;
    let mut stack = heart(200, 1, FULL);
    stack.put_on(heart(250, 4, FULL));
    let stack_id = stack.id;
    let carried = carrying(vec![stack]);
    let weighed = |grams| OrderInput::Weighed {
        stack: stack_id,
        grams,
    };
    let fry = |inputs| check(&carried, &order(Tool::Pan, inputs), town());
    let grams = |inputs| -> u32 {
        let checked = fry(inputs).unwrap();
        let portions = checked.planned.outputs[0].portions.iter();
        let grams = portions.map(|portion| match portion {
            Portion::Food { grams, .. } => *grams,
            Portion::Water { .. } => 0,
        });
        grams.sum()
    };
    assert_eq!(grams(vec![weighed(120)]), 120);
    assert_eq!(grams(vec![weighed(300), weighed(150)]), 450);
    let more = fry(vec![weighed(300), weighed(151)]);
    assert_eq!(more, Err(OrderRefused::TooFew));
    let most = fry(vec![weighed(u32::MAX), weighed(u32::MAX)]);
    assert_eq!(most, Err(OrderRefused::TooFew));
    assert_eq!(fry(vec![weighed(0)]), Err(OrderRefused::Food));
    // Not by the piece and by weight at once.
    let one = OrderInput::Food {
        stack: stack_id,
        count: 1,
    };
    assert_eq!(fry(vec![one, weighed(10)]), Err(OrderRefused::TooFew));
    // Only what comes off an animal in pieces.
    let eggs = carrying(vec![eggs(2)]);
    let egg = OrderInput::Weighed {
        stack: Id::for_test(1),
        grams: 50,
    };
    let refused = check(&eggs, &order(Tool::Pan, vec![egg]), town());
    assert_eq!(refused, Err(OrderRefused::Food));
}
