//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, source and culture out; greyed while
//! running), and what one run would make: the first output's frame (it
//! can't be picked up) at its least quality, every output's name, the
//! chance, diet labels and Well Fed (`shared::cooking::plan`, by the
//! server's own check); and, under the grid, the steps allowed and the
//! kitchen.

use bevy::prelude::*;
use shared::alchemy::steps_allowed;
use shared::companion::Task;
use shared::cooking::{CookingSkills, OrderRefused, Refused};
use shared::protocol::ClientMessage;

use super::bench::{Bench, Running};
use super::beyond::beyond_words;
use super::boxes::FORM;
use super::kitchen::Kitchens;
use super::markup::WORDS;
use super::words::{
    chance_words, kitchen_words, output_item, output_lines, output_name, refused_words,
};
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::common::companions::OwnCompanions;
use crate::connection::ToServer;
use crate::craft_panel::space_shown;
use crate::craft_panel::{Workers, press_count, show_buttons, work_ask};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};
use crate::inventory::Carried;

/// Instead of what the process makes, while a recipe's ghosts are left.
const MISSING: &str = "Missing ingredients (red): pick them up or drop them on their     ghosts, or click or tap a ghost to cook without it.";

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// The Worker, Start, Stop, Clear and the count's buttons. With a hireling
/// as the Worker, Start shows it the recipe (`worker.rs`) to cook at the
/// hearth faced, or where it stands.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut bench, mut workers): (ResMut<Bench>, ResMut<Workers>),
    (carried, sheet, kitchens): (Res<Carried>, Res<CharacterSheet>, Res<Kitchens>),
    time: Res<Time>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("cooking", name) = event.id.parts() else {
            continue;
        };
        if workers.press(event, FORM) {
            continue;
        }
        if event.value != UiValue::Pressed {
            continue;
        }
        let checked = bench.check(&carried.0, &kitchens.0, CookingSkills::of(&sheet.0.skills));
        let own = bench.most_runs(&carried.0, checked.as_ref().ok());
        let most = workers.most(FORM, own);
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                to_server.write(ToServer(ClientMessage::CancelAbility));
            }
            "start" if workers.of(FORM).is_some() => {
                let Some(who) = workers.of(FORM) else {
                    continue;
                };
                let Some(recipe) = bench.hireling_recipe(&carried.0, &kitchens.0) else {
                    continue;
                };
                let culture = bench.culture.is_some();
                let count = bench.count.min(most);
                let task = Task::Cook {
                    recipe,
                    count,
                    culture,
                };
                to_server.write(ToServer(work_ask(who, kitchens.0.bench, task)));
            }
            "start" if bench.missing_any(&carried.0) => {}
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let order = bench.order(bench.count.min(most), &kitchens.0);
                to_server.write(ToServer(ClientMessage::Cook(order)));
                bench.made = None;
                let now = time.elapsed_secs_f64();
                bench.running = Some(Running::asked(now, checked.planned));
            }
            "clear" if !bench.is_running() => bench.clear(),
            _ => {}
        }
    }
}

/// Says what the process would make, whenever it, what is carried, the
/// skills or the kitchen change.
pub(super) fn show_side(
    bench: Res<Bench>,
    (carried, sheet, kitchens, wording): (
        Res<Carried>,
        Res<CharacterSheet>,
        Res<Kitchens>,
        Res<Wording>,
    ),
    mut product: Query<&mut SlotShown, With<ProductSlot>>,
    added: Query<(), Added<ProductSlot>>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    mut dom: Dom,
) {
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    let workers_changed = owned.is_changed() || workers.is_changed();
    if !bench.is_open()
        || !(changed || kitchens.is_changed() || !added.is_empty() || workers_changed)
    {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, FORM, &owned);
    }
    let kitchen = &kitchens.0;
    let skills = CookingSkills::of(&sheet.0.skills);
    dom.set_text("cooking/words", WORDS);
    dom.set_text("cooking/kitchen", kitchen_words(kitchen));
    let allowed = steps_allowed(skills.cooking_percent());
    let steps = bench.steps.len();
    dom.set_text(
        "cooking/steps",
        format!(
            "Steps: {steps} ({allowed} allowed; each past that halves the chance, a join counts 1½)"
        ),
    );
    let checked = bench.check(&carried.0, kitchen, skills);
    let own = bench.most_runs(&carried.0, checked.as_ref().ok());
    let most = workers.most(FORM, own);
    let missing = bench.missing_any(&carried.0);
    let can_start = match workers.of(FORM) {
        // Its own pack is checked by the server.
        Some(_) => !bench.steps.is_empty(),
        None => checked.is_ok() && !missing,
    };
    let running = (bench.is_running(), can_start);
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_beyond(&mut dom, &bench, skills, &wording.0);
    let first = checked
        .as_ref()
        .ok()
        .and_then(|c| c.planned.outputs.first());
    let item = (bench.made.clone()).or_else(|| first.map(|o| output_item(o, o.quality)));
    for mut shown in &mut product {
        let new = space_shown(
            item.as_ref().map(|i| (i, i.count())),
            Handle::default(),
            None,
        );
        let new = SlotShown { icon: None, ..new };
        shown.set_if_neq(new);
    }
    match &checked {
        Ok(_) if missing => {
            dom.set_text("cooking/product_name", MISSING);
            dom.set_text("cooking/chance", "");
            dom.set_text("cooking/about", "");
        }
        Ok(checked) => {
            let outputs = &checked.planned.outputs;
            let names: Vec<String> = outputs.iter().map(output_name).collect();
            dom.set_text("cooking/product_name", names.join("\n"));
            dom.set_text("cooking/chance", chance_words(checked.planned.chance));
            let mut about = Vec::new();
            for output in outputs {
                if outputs.len() > 1 {
                    about.push(output_name(output));
                }
                about.extend(output_lines(output, &wording.0));
            }
            dom.set_text("cooking/about", about.join("\n"));
        }
        Err(why) => {
            let empty = matches!(why, OrderRefused::Rules(Refused::NoSteps));
            let words = if missing {
                MISSING.to_owned()
            } else if empty {
                "Add a step.".to_owned()
            } else {
                refused_words(why, kitchen.heat)
            };
            dom.set_text("cooking/product_name", words);
            dom.set_text("cooking/chance", "");
            dom.set_text("cooking/about", "");
        }
    }
}

/// Under the grid: the beyond-skill note, when the process has more steps
/// than the Cooking skill allows.
fn show_beyond(dom: &mut Dom, bench: &Bench, skills: CookingSkills, lang: &shared::lang::Lang) {
    let words = beyond_words(bench.halves(), skills, lang);
    dom.set_flag("cooking/beyond", "hidden", words.is_none());
    dom.set_text("cooking/beyond", words.unwrap_or_default());
}
