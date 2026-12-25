//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the design; greyed
//! while running), and what one run makes: the product's frame (it can't
//! be picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is working, the Cards'
//! carding or combing and the loom's options while those are on a row with
//! no design, what the design takes, and the note when it is beyond the
//! tailor's skill.

use bevy::prelude::*;
use shared::clothing::{Pattern, Weave};
use shared::companion::Task;
use shared::crafting_bench::Craft;
use shared::herb::{skill_percent, skill_value};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};
use shared::tailoring::{OPTIONS, TAILORING, Tool};
use shared::underclothes::Cloth;

use super::bench::{Bench, Running};
use super::checker::Checker;
use super::here::ShopNow;
use super::markup::{AT_LOOM, AT_TABLE, AT_WHEEL, AWAY, IN_TOWN, WORDS};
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

/// The loom's weaves in their dropdown's order.
pub(super) const WEAVES: [Weave; 5] = [
    Weave::Plain,
    Weave::Twill,
    Weave::Velvet,
    Weave::Brocade,
    Weave::Damask,
];

/// The loom's patterns in their dropdown's order.
pub(super) const PATTERNS: [Pattern; 4] = [
    Pattern::Plain,
    Pattern::Striped,
    Pattern::Checked,
    Pattern::Tartan,
];

/// The loom's cloths in their dropdown's order.
pub(super) const CLOTHS: [Cloth; 3] = [Cloth::Plain, Cloth::Lawn, Cloth::Net];

/// A dropdown's index of `value` among `all`.
fn index_of<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|v| v == value).unwrap_or(0)
}

/// Start, Stop, Clear, the count's buttons, and the Cards' and loom's
/// choices.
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
            ("combed", UiValue::Choice { index, .. }) => bench.combed = *index == 1,
            ("weave", UiValue::Choice { index, .. }) => {
                bench.cloth.weave = WEAVES.get(*index).copied().unwrap_or(Weave::Plain)
            }
            ("pattern", UiValue::Choice { index, .. }) => {
                bench.cloth.pattern = PATTERNS.get(*index).copied().unwrap_or(Pattern::Plain)
            }
            ("cloth", UiValue::Choice { index, .. }) => {
                bench.cloth.cloth = CLOTHS.get(*index).copied().unwrap_or(Cloth::Plain)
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
            let shop = &checker.shop.0;
            let Ok(order) = bench.hireling_order(bench.count, (carried, shop)) else {
                return;
            };
            let at = order.bench;
            let task = Task::Tailor(Box::new(order));
            to_server.write(ToServer(work_ask(who, at, task)));
        }
        "start" => {
            let count = bench.count.min(most);
            let Ok((order, checked)) =
                bench.checked_order(count, (carried, &checker.shop.0, skills))
            else {
                return;
            };
            let made = product_item(&checked, carried.creature);
            let wheel = checker.shop.0.tailorshop().wheel();
            bench.spans = step_seconds(&order, skills, wheel);
            to_server.write(ToServer(ClientMessage::Tailor(order)));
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
    dom.set_text("tailoring/words", WORDS);
    dom.set_text("tailoring/where", where_words(&checker.shop.0));
    let checked = checker.check(&bench);
    let most = workers.most(FORM, checker.most_runs(&bench, checked.as_ref().ok()));
    let theirs = (bench.hireling_order(1, (carried, &checker.shop.0))).is_ok();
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
    dom.set_text("tailoring/product_name", &name);
    dom.set_text("tailoring/chance", &chance);
}

/// Where the player is working, in words.
fn where_words(shop: &ShopNow) -> &'static str {
    match (shop.bench.as_ref().map(|(_, _, craft)| *craft), shop.town) {
        (Some(Craft::SpinningWheel), _) => AT_WHEEL,
        (Some(Craft::Loom), _) => AT_LOOM,
        (Some(_), _) => AT_TABLE,
        (None, true) => IN_TOWN,
        (None, false) => AWAY,
    }
}

/// The Cards' and loom's choices while they are on a row with no design;
/// what the design takes, and the note when it is beyond Tailoring.
fn show_choices(bench: &Bench, skills: &Skills, wording: &Wording, dom: &mut Dom) {
    let process = bench.draft.is_none();
    let cards = process && bench.has(Tool::Cards);
    let loom = process && bench.has(Tool::BandLoom);
    dom.set_flag("tailoring/cards_row", "hidden", !cards);
    dom.set_flag("tailoring/loom_row", "hidden", !loom);
    dom.set(
        "tailoring/combed",
        "value",
        if bench.combed { "1" } else { "0" },
    );
    let ask = bench.cloth;
    dom.set(
        "tailoring/weave",
        "value",
        &index_of(&WEAVES, &ask.weave).to_string(),
    );
    dom.set(
        "tailoring/pattern",
        "value",
        &index_of(&PATTERNS, &ask.pattern).to_string(),
    );
    dom.set(
        "tailoring/cloth",
        "value",
        &index_of(&CLOTHS, &ask.cloth).to_string(),
    );
    let draft = bench.draft.as_ref().map(|(d, _)| d);
    dom.set_text(
        "tailoring/needs",
        draft.map(needs_words).unwrap_or_default(),
    );
    let beyond = draft.and_then(|draft| {
        let name = SkillId::find(TAILORING).map_or("Tailoring", SkillId::name);
        let percent = skill_percent(skill_value(skills, TAILORING));
        beyond_words(draft, &OPTIONS, (name, percent), &wording.0)
    });
    dom.set_text("tailoring/beyond", beyond.unwrap_or_default());
}
