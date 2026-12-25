//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the form; greyed
//! while running), and what one run makes: the product's frame (it can't be
//! picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is working, the Mould
//! switch while blowing, what the form takes, and the note when it is
//! beyond the glassblower's skill.

use bevy::prelude::*;
use shared::companion::Task;
use shared::glassblowing::{GLASSBLOWING, OPTIONS};
use shared::herb::{skill_percent, skill_value};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};

use super::bench::{Bench, Running};
use super::checker::Checker;
use super::here::WorksNow;
use super::markup::{AT_FURNACE, AWAY, COLD_FURNACE, IN_TOWN, WORDS};
use super::refusals::unready_words;
use super::run::step_seconds;
use super::tools::FORM;
use super::words::{chance_words, melt_grams, needs_words, product_item, product_name};
use crate::common::Wording;
use crate::common::companions::OwnCompanions;
use crate::connection::ToServer;
use crate::craft_panel::{
    Workers, beyond_words, press_count, show_buttons, space_shown, stop_run, work_ask,
};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// Start, Stop, Clear, the count's buttons, and the Mould switch.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut bench, mut workers): (ResMut<Bench>, ResMut<Workers>),
    checker: Checker,
    time: Res<Time>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let (FORM, name) = event.id.parts() else {
            continue;
        };
        if workers.press(event, FORM) {
            continue;
        }
        match (name, &event.value) {
            ("mould", UiValue::Flag(on)) => {
                if !bench.is_running() {
                    bench.mould = *on;
                }
                continue;
            }
            (_, UiValue::Pressed) => {}
            _ => continue,
        }
        let carried = &checker.carried.0;
        let checked = checker.check(&bench);
        let most = workers.most(FORM, checker.most_runs(&bench, checked.as_ref().ok()));
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                stop_run(&mut bench.running, &mut to_server);
            }
            "start" if let Some(who) = workers.of(FORM) => {
                let Ok(order) = bench.order(bench.count, carried, &checker.works.0) else {
                    continue;
                };
                let at = order.bench;
                let task = Task::Glassblow(Box::new(order));
                to_server.write(ToServer(work_ask(who, at, task)));
            }
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let count = bench.count.min(most);
                let Ok(order) = bench.order(count, carried, &checker.works.0) else {
                    continue;
                };
                let made = product_item(&checked, carried.creature);
                bench.spans = step_seconds(&checked, &checker.sheet.0.skills);
                to_server.write(ToServer(ClientMessage::Glassblow(order)));
                bench.made = None;
                bench.running = Some(Running {
                    asked: time.elapsed_secs_f64(),
                    started: false,
                    planned: made,
                });
            }
            "clear" if !bench.is_running() => bench.clear(),
            _ => {}
        }
    }
}

/// Says what the row would make, whenever it, what is carried, the skills
/// or the workshop change.
pub(super) fn show_side(
    bench: Res<Bench>,
    checker: Checker,
    wording: Res<Wording>,
    mut product: Query<&mut SlotShown, With<ProductSlot>>,
    added: Query<(), Added<ProductSlot>>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    mut dom: Dom,
) {
    let changed = bench.is_changed() || checker.changed() || !added.is_empty();
    if !bench.is_open() || !(changed || owned.is_changed() || workers.is_changed()) {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, FORM, &owned);
    }
    let carried = &checker.carried.0;
    dom.set_text("glassblowing/words", WORDS);
    dom.set_text("glassblowing/where", where_words(&checker.works.0));
    let checked = checker.check(&bench);
    let most = workers.most(FORM, checker.most_runs(&bench, checked.as_ref().ok()));
    let theirs = bench.order(1, carried, &checker.works.0).is_ok();
    let running = (
        bench.is_running(),
        workers.ready(FORM, checked.is_ok(), theirs),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_choices(&bench, &checker.sheet.0.skills, &wording, &mut dom);
    let made = (checked.as_ref().ok()).and_then(|c| product_item(c, carried.creature));
    for mut shown in &mut product {
        let new = space_shown(made.as_ref().map(|item| (item, 1)), Handle::default(), None);
        shown.set_if_neq(SlotShown { icon: None, ..new });
    }
    let (name, chance) = match (&checked, &made) {
        (Ok(checked), Some(item)) => (
            product_name(item, melt_grams(checked)),
            chance_words(checked.planned().chance),
        ),
        (Ok(_), None) => ("Nothing worth keeping.".to_owned(), String::new()),
        (Err(why), _) => (unready_words(*why), String::new()),
    };
    dom.set_text("glassblowing/product_name", &name);
    dom.set_text("glassblowing/chance", &chance);
}

/// Where the player is working, in words.
fn where_words(works: &WorksNow) -> &'static str {
    match (works.bench.is_some(), works.lit, works.town) {
        (true, true, _) => AT_FURNACE,
        (true, false, _) => COLD_FURNACE,
        (_, _, true) => IN_TOWN,
        _ => AWAY,
    }
}

/// The Mould switch while blowing; what the form takes, and the note when
/// it is beyond Glassblowing.
fn show_choices(bench: &Bench, skills: &Skills, wording: &Wording, dom: &mut Dom) {
    let blowing = !bench.melts() && !bench.steps.is_empty();
    dom.set_flag("glassblowing/mould_row", "hidden", !blowing);
    dom.set_flag("glassblowing/mould", "checked", bench.mould);
    dom.set_flag("glassblowing/mould", "disabled", bench.is_running());
    let draft = (bench.draft.as_ref())
        .filter(|_| !bench.melts())
        .map(|(d, _)| d);
    dom.set_text(
        "glassblowing/needs",
        draft.map(needs_words).unwrap_or_default(),
    );
    let beyond = draft.and_then(|draft| {
        let name = SkillId::find(GLASSBLOWING).map_or("Glassblowing", SkillId::name);
        let percent = skill_percent(skill_value(skills, GLASSBLOWING));
        beyond_words(draft, &OPTIONS, (name, percent), &wording.0)
    });
    dom.set_text("glassblowing/beyond", beyond.unwrap_or_default());
}
