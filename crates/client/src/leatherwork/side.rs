//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the template;
//! greyed while running), and what one run makes: the product's frame (it
//! can't be picked up) at its least quality, its name and the chance, or
//! why it can't be run. Under the steps: where the player is working, what
//! Ash makes while the Vat is on the row, what the template takes, and the
//! note when it is beyond the leatherworker's sub-skills.

use bevy::prelude::*;
use shared::companion::Task;
use shared::herb::{skill_percent, skill_value};
use shared::leatherwork::{LEATHERWORK, OPTIONS};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};

use super::bench::{Bench, Running};
use super::checker::Checker;
use super::here::ShopNow;
use super::markup::{AT_BENCH, AT_TANNERY, AWAY, IN_TOWN, WORDS};
use super::refusals::unready_words;
use super::run::step_seconds;
use super::tools::FORM;
use super::words::{chance_words, needs_words, planned, product_item, product_name};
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

/// Start, Stop, Clear, the count's buttons, and what Ash makes.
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
            ("ash", UiValue::Choice { index, .. }) => {
                bench.parchment = *index == 1;
                continue;
            }
            (_, UiValue::Pressed) => {}
            _ => continue,
        }
        let checked = checker.check(&bench);
        let most = bench.most_runs(&checker.carried.0, checked.as_ref().ok());
        let most = workers.most(FORM, most);
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                stop_run(&mut bench.running, &mut to_server);
            }
            "start" if let Some(who) = workers.of(FORM) => {
                let Ok(order) = bench.order(bench.count, &checker.shop.0) else {
                    continue;
                };
                let at = order.bench;
                let task = Task::Leatherwork(Box::new(order));
                to_server.write(ToServer(work_ask(who, at, task)));
            }
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let Ok(order) = bench.order(bench.count.min(most), &checker.shop.0) else {
                    continue;
                };
                let made = product_item(&checked, checker.carried.0.creature);
                bench.spans = step_seconds(&order, &checker.sheet.0.skills);
                to_server.write(ToServer(ClientMessage::Leatherwork(order)));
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

/// Says what the row would make, whenever it, what is carried, the skills,
/// the workshop or the Vat change.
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
    dom.set_text("leatherwork/words", WORDS);
    dom.set_text("leatherwork/where", where_words(&checker.shop.0));
    let checked = checker.check(&bench);
    let most = workers.most(FORM, bench.most_runs(carried, checked.as_ref().ok()));
    let theirs = bench.order(1, &checker.shop.0).is_ok();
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
        (Ok(checked), Some(item)) => (product_name(item), chance_words(planned(checked).chance)),
        (Ok(_), None) => ("Nothing worth keeping.".to_owned(), String::new()),
        (Err(why), _) => (unready_words(*why), String::new()),
    };
    dom.set_text("leatherwork/product_name", &name);
    dom.set_text("leatherwork/chance", &chance);
}

/// Where the player is working, in words.
fn where_words(shop: &ShopNow) -> &'static str {
    match (shop.bench.is_some(), shop.tannery.is_some(), shop.town) {
        (true, _, _) => AT_BENCH,
        (_, true, _) => AT_TANNERY,
        (_, _, true) => IN_TOWN,
        _ => AWAY,
    }
}

/// What Ash makes while the Vat is on the row; what the template takes,
/// and the note when it is beyond Leatherwork.
fn show_choices(bench: &Bench, skills: &Skills, wording: &Wording, dom: &mut Dom) {
    dom.set_flag("leatherwork/ash_row", "hidden", !bench.tans());
    dom.set(
        "leatherwork/ash",
        "value",
        if bench.parchment { "1" } else { "0" },
    );
    let draft = (bench.draft.as_ref())
        .filter(|_| !bench.tans())
        .map(|(d, _)| d);
    dom.set_text(
        "leatherwork/needs",
        draft.map(needs_words).unwrap_or_default(),
    );
    let beyond = draft.and_then(|draft| {
        let name = SkillId::find(LEATHERWORK).map_or("Leatherwork", SkillId::name);
        let percent = skill_percent(skill_value(skills, LEATHERWORK));
        beyond_words(draft, &OPTIONS, (name, percent), &wording.0)
    });
    dom.set_text("leatherwork/beyond", beyond.unwrap_or_default());
}
