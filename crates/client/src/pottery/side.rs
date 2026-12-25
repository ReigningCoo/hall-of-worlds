//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the form; greyed
//! while running), and what one run makes: the product's frame (it can't be
//! picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is working, what the
//! form takes, and the note when it is beyond the potter's skill.

use bevy::prelude::*;
use shared::companion::Task;
use shared::herb::{skill_percent, skill_value};
use shared::lang::{Args, Lang};
use shared::pottery::{OPTIONS, POTTERY};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};

use super::bench::{Bench, Running};
use super::checker::Checker;
use super::here::ShopNow;
use super::order::settle;
use super::refusals::unready_words;
use super::run::step_seconds;
use super::tools::FORM;
use super::words::{chance_words, needs_words, planned, product_item, product_name};
use crate::common::companions::OwnCompanions;
use crate::common::{Wording, written};
use crate::connection::ToServer;
use crate::craft_panel::{
    Workers, beyond_words, press_count, show_buttons, space_shown, stop_run, work_ask,
};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// Start, Stop, Clear and the count's buttons.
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
        if event.value != UiValue::Pressed {
            continue;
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
                let Ok(mut order) = bench.order(bench.count, &checker.shop.0, carried) else {
                    continue;
                };
                if let Ok(checked) = &checked {
                    settle(&mut order, checked);
                }
                let at = order.bench;
                let task = Task::Pottery(Box::new(order));
                to_server.write(ToServer(work_ask(who, at, task)));
            }
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let count = bench.count.min(most);
                let Ok(mut order) = bench.order(count, &checker.shop.0, carried) else {
                    continue;
                };
                settle(&mut order, &checked);
                let made = product_item(&checked, carried.creature);
                bench.spans = step_seconds(&order, &checker.sheet.0.skills);
                to_server.write(ToServer(ClientMessage::Pottery(order)));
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
    let lang = &wording.0;
    let say = |id: &str| written(lang.render(id, &Args::new()));
    let carried = &checker.carried.0;
    dom.set_text("pottery/words", say("pottery-words"));
    dom.set_text("pottery/where", say(where_id(&checker.shop.0)));
    let checked = checker.check(&bench);
    let most = workers.most(FORM, checker.most_runs(&bench, checked.as_ref().ok()));
    let theirs = bench.order(1, &checker.shop.0, carried).is_ok();
    let running = (
        bench.is_running(),
        workers.ready(FORM, checked.is_ok(), theirs),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_needs(&bench, &checker.sheet.0.skills, lang, &mut dom);
    let made = (checked.as_ref().ok()).and_then(|c| product_item(c, carried.creature));
    for mut shown in &mut product {
        let new = space_shown(made.as_ref().map(|item| (item, 1)), Handle::default(), None);
        shown.set_if_neq(SlotShown { icon: None, ..new });
    }
    let (name, chance) = match (&checked, &made) {
        (Ok(checked), Some(item)) => (
            product_name(item),
            chance_words(planned(checked).chance, lang),
        ),
        (Ok(_), None) => (say("pottery-nothing"), String::new()),
        (Err(why), _) => (unready_words(*why, lang), String::new()),
    };
    dom.set_text("pottery/product_name", &name);
    dom.set_text("pottery/chance", &chance);
}

/// Where the player is working, as a message id.
pub(super) fn where_id(shop: &ShopNow) -> &'static str {
    match (shop.bench.is_some(), shop.wheel, shop.kiln, shop.lit) {
        (true, true, _, _) => "pottery-at-wheel",
        (true, _, true, true) => "pottery-at-kiln",
        (true, _, true, false) => "pottery-at-cold-kiln",
        (false, true, _, _) => "pottery-in-town",
        _ => "pottery-away",
    }
}

/// What the form takes, and the note when it is beyond Pottery.
fn show_needs(bench: &Bench, skills: &Skills, lang: &Lang, dom: &mut Dom) {
    let draft = bench.draft.as_ref().map(|(draft, _)| draft);
    let needs = draft.map(|draft| needs_words(draft, lang));
    dom.set_text("pottery/needs", needs.unwrap_or_default());
    let beyond = draft.and_then(|draft| {
        let name = SkillId::find(POTTERY).map_or("Pottery", SkillId::name);
        let percent = skill_percent(skill_value(skills, POTTERY));
        beyond_words(draft, &OPTIONS, (name, percent), lang)
    });
    dom.set_text("pottery/beyond", beyond.unwrap_or_default());
}
