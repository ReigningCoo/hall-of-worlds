//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the design; greyed
//! while running), and what one run makes: the product's frame (it can't
//! be picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is working, the Lap's
//! cut while the Lap is on the rows, what the design takes, and the note
//! when it is beyond the jeweller's skill.

use bevy::prelude::*;
use shared::companion::Task;
use shared::crafting_bench::Craft;
use shared::herb::{skill_percent, skill_value};
use shared::item_form::Cut;
use shared::jewellery::{JEWELLERY, OPTIONS, Tool};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};

use super::bench::{Bench, Running};
use super::checker::Checker;
use super::here::ShopNow;
use super::markup::{AT_BENCH, AT_FORGE, AT_WHEEL, AWAY, IN_TOWN, WORDS};
use super::refusals::unready_words;
use super::run::step_seconds;
use super::tools::FORM;
use super::words::{chance_words, needs_words, product_name, products};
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

/// The Lap's cuts in their dropdown's order.
pub(super) const CUTS: [Cut; 8] = [
    Cut::Cabochon,
    Cut::Cushion,
    Cut::Emerald,
    Cut::Oval,
    Cut::Pear,
    Cut::Princess,
    Cut::Round,
    Cut::Trillion,
];

/// Start, Stop, Clear, the count's buttons, and the Lap's cut.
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
            ("cut", UiValue::Choice { index, .. }) => {
                bench.cut = CUTS.get(*index).copied().unwrap_or(Cut::Cabochon)
            }
            (_, UiValue::Pressed) => press(
                name,
                (&mut bench, &workers),
                &checker,
                time.elapsed_secs_f64(),
                &mut to_server,
            ),
            _ => {}
        }
    }
}

/// A button pressed.
fn press(
    name: &str,
    (bench, workers): (&mut Bench, &Workers),
    checker: &Checker,
    now: f64,
    to_server: &mut MessageWriter<ToServer>,
) {
    let carried = &checker.carried.0;
    let skills = &checker.sheet.0.skills;
    let checked = checker.check(bench);
    let most = workers.most(FORM, checker.most_runs(bench, checked.as_ref().ok()));
    if press_count(name, &mut bench.count, most) {
        return;
    }
    match name {
        "start" if bench.is_running() => {
            stop_run(&mut bench.running, to_server);
        }
        "start" if let Some(who) = workers.of(FORM) => {
            let Ok(order) = bench.order(bench.count, &checker.shop.0) else {
                return;
            };
            let at = order.bench;
            let task = Task::Jewellery(Box::new(order));
            to_server.write(ToServer(work_ask(who, at, task)));
        }
        "start" => {
            let count = bench.count.min(most);
            let Ok((order, checked)) =
                bench.checked_order(count, (carried, &checker.shop.0, skills))
            else {
                return;
            };
            let made = products(&checked, carried.creature).into_iter().next();
            bench.spans = step_seconds(&checked, skills);
            to_server.write(ToServer(ClientMessage::Jewellery(order)));
            bench.made = None;
            bench.running = Some(Running {
                asked: now,
                started: false,
                planned: made,
            });
        }
        "clear" if !bench.is_running() => bench.clear(),
        _ => {}
    }
}

/// Says what the process would make, whenever it, what is carried, the
/// skills or the workshop change.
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
    dom.set_text("jewellery/words", WORDS);
    dom.set_text("jewellery/where", where_words(&checker.shop.0));
    let checked = checker.check(&bench);
    let most = workers.most(FORM, checker.most_runs(&bench, checked.as_ref().ok()));
    let theirs = bench.order(1, &checker.shop.0).is_ok();
    let running = (
        bench.is_running(),
        workers.ready(FORM, checked.is_ok(), theirs),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_choices(&bench, &checker.sheet.0.skills, &wording, &mut dom);
    let made = (checked.as_ref().ok()).map_or(Vec::new(), |c| products(c, carried.creature));
    for mut shown in &mut product {
        let first = made.first().map(|item| (item, 1));
        let new = space_shown(first, Handle::default(), None);
        shown.set_if_neq(SlotShown { icon: None, ..new });
    }
    let (name, chance) = match &checked {
        Ok(_) if made.is_empty() => ("Nothing worth keeping.".to_owned(), String::new()),
        Ok(checked) => (product_name(&made), chance_words(checked.planned.chance)),
        Err(why) => (unready_words(*why), String::new()),
    };
    dom.set_text("jewellery/product_name", &name);
    dom.set_text("jewellery/chance", &chance);
}

/// Where the player is working, in words.
fn where_words(shop: &ShopNow) -> &'static str {
    match (shop.bench.map(|(_, craft)| craft), shop.town, shop.lapidary) {
        (Some(Craft::JewellersBench), ..) => AT_BENCH,
        (Some(Craft::LapidaryWheel), ..) => AT_WHEEL,
        (Some(_), ..) => AT_FORGE,
        (None, true, _) => IN_TOWN,
        (None, false, true) => AT_WHEEL,
        (None, false, false) => AWAY,
    }
}

/// The Lap's cut while the Lap is on the rows; what the design takes, and
/// the note when it is beyond Jewellery.
fn show_choices(bench: &Bench, skills: &Skills, wording: &Wording, dom: &mut Dom) {
    dom.set_flag("jewellery/lap_row", "hidden", !bench.has(Tool::Lap));
    let cut = CUTS.iter().position(|&cut| cut == bench.cut).unwrap_or(0);
    dom.set("jewellery/cut", "value", &cut.to_string());
    let draft = bench.draft.as_ref().map(|(d, _)| d);
    dom.set_text(
        "jewellery/needs",
        draft.map(needs_words).unwrap_or_default(),
    );
    let beyond = draft.and_then(|draft| {
        let name = SkillId::find(JEWELLERY).map_or("Jewellery", SkillId::name);
        let percent = skill_percent(skill_value(skills, JEWELLERY));
        beyond_words(draft, &OPTIONS, (name, percent), &wording.0)
    });
    dom.set_text("jewellery/beyond", beyond.unwrap_or_default());
}
