//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the pattern; greyed
//! while running), and what one run makes: the product's frame (it can't
//! be picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is smithing, the folds
//! while two ingots are welded, what the pattern takes, and the note when
//! it is beyond the product sub-skill.

use bevy::prelude::*;
use shared::companion::Task;
use shared::herb::{skill_percent, skill_value};
use shared::protocol::ClientMessage;
use shared::skill::{SkillId, Skills};
use shared::smithing::{Blank, OPTIONS, Step};

use super::bench::{Bench, FOLDS, Running};
use super::here::{Forge, SmithyNow};
use super::markup::{AT_FORGE, AWAY, COLD_FORGE, IN_TOWN, WORDS};
use super::refusals::unready_words;
use super::run::step_seconds;
use super::tools::FORM;
use super::words::{chance_words, needs_words, product_item, product_name};
use crate::character::CharacterSheet;
use crate::common::Wording;
use crate::common::companions::OwnCompanions;
use crate::connection::ToServer;
use crate::craft_panel::{
    Workers, beyond_words, press_count, show_buttons, space_shown, stop_run, work_ask,
};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};
use crate::inventory::Carried;

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// Start, Stop, Clear, the count's buttons, and the folds.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut bench, mut workers): (ResMut<Bench>, ResMut<Workers>),
    (carried, sheet, forge): (Res<Carried>, Res<CharacterSheet>, Res<Forge>),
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
            ("folds", UiValue::Choice { index, .. }) => {
                bench.folds = FOLDS.get(*index).copied().unwrap_or(FOLDS[0]);
                continue;
            }
            (_, UiValue::Pressed) => {}
            _ => continue,
        }
        let checked = bench.check(&carried.0, &forge.0, &sheet.0.skills);
        let most = workers.most(
            FORM,
            bench.most_runs(
                (&carried.0, &forge.0, &sheet.0.skills),
                checked.as_ref().ok(),
            ),
        );
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                stop_run(&mut bench.running, &mut to_server);
            }
            "start" if let Some(who) = workers.of(FORM) => {
                let Ok(order) = bench.order(bench.count, forge.0.bench_at()) else {
                    continue;
                };
                let task = Task::Smith(Box::new(order));
                to_server.write(ToServer(work_ask(who, forge.0.bench_at(), task)));
            }
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let Ok(order) = bench.order(bench.count.min(most), forge.0.bench_at()) else {
                    continue;
                };
                let made = product_item(&checked, carried.0.creature);
                to_server.write(ToServer(ClientMessage::Smith(order)));
                bench.made = None;
                bench.spans = step_seconds(&checked, &sheet.0.skills);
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
/// or the smithy change.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_side(
    bench: Res<Bench>,
    (carried, sheet, forge): (Res<Carried>, Res<CharacterSheet>, Res<Forge>),
    wording: Res<Wording>,
    mut product: Query<&mut SlotShown, With<ProductSlot>>,
    added: Query<(), Added<ProductSlot>>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    mut dom: Dom,
) {
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    let changed = changed || owned.is_changed() || workers.is_changed();
    if !bench.is_open() || !(changed || forge.is_changed() || !added.is_empty()) {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, FORM, &owned);
    }
    dom.set_text("smithing/words", WORDS);
    dom.set_text("smithing/where", where_words(&forge.0));
    let checked = bench.check(&carried.0, &forge.0, &sheet.0.skills);
    let most = workers.most(
        FORM,
        bench.most_runs(
            (&carried.0, &forge.0, &sheet.0.skills),
            checked.as_ref().ok(),
        ),
    );
    let theirs = bench.order(1, None).is_ok();
    let running = (
        bench.is_running(),
        workers.ready(FORM, checked.is_ok(), theirs),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_choices(&bench, &sheet.0.skills, &wording, &mut dom);
    let made = (checked.as_ref().ok()).and_then(|c| product_item(c, carried.0.creature));
    for mut shown in &mut product {
        let new = space_shown(made.as_ref().map(|item| (item, 1)), Handle::default(), None);
        shown.set_if_neq(SlotShown { icon: None, ..new });
    }
    match (&checked, &made) {
        (Ok(checked), Some(item)) => {
            dom.set_text("smithing/product_name", product_name(item));
            dom.set_text("smithing/chance", chance_words(checked.planned.chance));
        }
        (Ok(_), None) => {
            dom.set_text("smithing/product_name", "Nothing worth keeping.");
            dom.set_text("smithing/chance", "");
        }
        (Err(why), _) => {
            dom.set_text("smithing/product_name", unready_words(*why));
            dom.set_text("smithing/chance", "");
        }
    }
}

/// Where the player is smithing, in words.
fn where_words(smithy: &SmithyNow) -> &'static str {
    match (smithy.bench.is_some(), smithy.town, smithy.heat.lit) {
        (true, _, true) => AT_FORGE,
        (true, _, false) => COLD_FORGE,
        (false, true, _) => IN_TOWN,
        _ => AWAY,
    }
}

/// The folds while two ingots are welded with no pattern; what the pattern
/// takes, and the note when it is beyond the product sub-skill.
fn show_choices(bench: &Bench, skills: &Skills, wording: &Wording, dom: &mut Dom) {
    let draft = bench.draft.as_ref().map(|(draft, _)| draft);
    let welding = draft.is_none() && bench.has(Step::Weld);
    dom.set_flag("smithing/folds_row", "hidden", !welding);
    let at = FOLDS
        .iter()
        .position(|&folds| folds == bench.folds)
        .unwrap_or(0);
    dom.set("smithing/folds", "value", &at.to_string());
    let needs = draft.and_then(needs_words).unwrap_or_default();
    dom.set_text("smithing/needs", needs);
    let beyond = draft.and_then(|draft| {
        let product = Blank::for_draft(draft)?.product_skill();
        let name = SkillId::find(product).map_or("Smithing", SkillId::name);
        let percent = skill_percent(skill_value(skills, product));
        beyond_words(draft, &OPTIONS, (name, percent), &wording.0)
    });
    dom.set_text("smithing/beyond", beyond.unwrap_or_default());
}
