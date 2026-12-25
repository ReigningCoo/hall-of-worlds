//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|`, Clear (every step, what is in them and the plan; greyed
//! while running), and what one run makes: the product's frame (it can't
//! be picked up) at its least quality, its name and the chance, or why it
//! can't be run. Under the steps: where the player is working, what a Froe
//! rives into while it processes a log, a cask's toast, and what a plan
//! takes.

use bevy::prelude::*;
use shared::cask::Toast;
use shared::companion::Task;
use shared::item::ItemKind;
use shared::protocol::ClientMessage;
use shared::woodwork::{Blank, Tool, WoodChecked};

use super::bench::{Bench, Running};
use super::here::Shop;
use super::markup::{AT_BENCH, AT_FIRE, AWAY, WORDS};
use super::tools::FORM;
use super::words::{chance_words, needs_words, product_item, product_name, unready_words};
use crate::character::CharacterSheet;
use crate::common::companions::OwnCompanions;
use crate::connection::ToServer;
use crate::craft_panel::{Workers, press_count, show_buttons, space_shown, work_ask};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};
use crate::inventory::Carried;

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// The Worker, Start, Stop, Clear, the count's buttons, and the rive and
/// toast choices. With a hireling as the Worker, Start shows it the order
/// (`craft_panel::Workers`).
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut bench, mut workers): (ResMut<Bench>, ResMut<Workers>),
    (carried, sheet, shop): (Res<Carried>, Res<CharacterSheet>, Res<Shop>),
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
            ("rive_into", UiValue::Choice { index, .. }) => {
                bench.rive_into = if *index == 1 {
                    Blank::Billet
                } else {
                    Blank::Stave
                };
                continue;
            }
            ("toast", UiValue::Choice { index, .. }) => {
                bench.toast = Toast::ALL.get(*index).copied().unwrap_or_default();
                continue;
            }
            (_, UiValue::Pressed) => {}
            _ => continue,
        }
        let checked = bench.check(&carried.0, &shop.0, &sheet.0.skills);
        let most = bench.most_runs(
            (&carried.0, &shop.0, &sheet.0.skills),
            checked.as_ref().ok(),
        );
        let most = workers.most(FORM, most);
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                to_server.write(ToServer(ClientMessage::CancelAbility));
            }
            "start" if let Some(who) = workers.of(FORM) => {
                let Ok(order) = bench.order(bench.count, shop.0.bench_at()) else {
                    continue;
                };
                let task = Task::Woodwork(Box::new(order));
                to_server.write(ToServer(work_ask(who, shop.0.bench_at(), task)));
            }
            "start" => {
                let Ok(checked) = checked else {
                    continue;
                };
                let Ok(order) = bench.order(bench.count.min(most), shop.0.bench_at()) else {
                    continue;
                };
                let made = product_item(&checked, &carried.0, shop.0.today);
                to_server.write(ToServer(ClientMessage::Woodwork(order)));
                bench.made = None;
                let now = time.elapsed_secs_f64();
                bench.running = Some(Running {
                    asked: now,
                    started: false,
                    planned: made.map(|(item, _)| item),
                });
            }
            "clear" if !bench.is_running() => bench.clear(),
            _ => {}
        }
    }
}

/// Says what the row would make, whenever it, what is to hand, the skills
/// or the workshop change.
pub(super) fn show_side(
    bench: Res<Bench>,
    (carried, sheet, shop): (Res<Carried>, Res<CharacterSheet>, Res<Shop>),
    mut product: Query<&mut SlotShown, With<ProductSlot>>,
    added: Query<(), Added<ProductSlot>>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    mut dom: Dom,
) {
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    let changed = changed || owned.is_changed() || workers.is_changed();
    if !bench.is_open() || !(changed || shop.is_changed() || !added.is_empty()) {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, FORM, &owned);
    }
    dom.set_text("woodwork/words", WORDS);
    let place = match (shop.0.workbench(), shop.0.fire) {
        (true, _) => AT_BENCH,
        (false, true) => AT_FIRE,
        (false, false) => AWAY,
    };
    dom.set_text("woodwork/where", place);
    let checked = bench.check(&carried.0, &shop.0, &sheet.0.skills);
    let most = workers.most(
        FORM,
        bench.most_runs(
            (&carried.0, &shop.0, &sheet.0.skills),
            checked.as_ref().ok(),
        ),
    );
    let theirs = bench.order(1, None).is_ok();
    let running = (
        bench.is_running(),
        workers.ready(FORM, checked.is_ok(), theirs),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    show_choices(&bench, &mut dom);
    let made = (checked.as_ref().ok()).and_then(|c| product_item(c, &carried.0, shop.0.today));
    for mut shown in &mut product {
        let stack = made.as_ref().map(|(item, count)| (item, *count));
        let new = space_shown(stack, Handle::default(), None);
        shown.set_if_neq(SlotShown { icon: None, ..new });
    }
    match (&checked, &made) {
        (Ok(checked), Some((item, count))) => {
            dom.set_text("woodwork/product_name", product_name((item, *count)));
            let chance = match checked {
                WoodChecked::Process(_) => String::new(),
                WoodChecked::Make(checked) => chance_words(checked.planned.chance),
            };
            dom.set_text("woodwork/chance", chance);
        }
        (Ok(_), None) => {
            dom.set_text("woodwork/product_name", "Nothing worth keeping.");
            dom.set_text("woodwork/chance", "");
        }
        (Err(why), _) => {
            dom.set_text("woodwork/product_name", unready_words(*why));
            dom.set_text("woodwork/chance", "");
        }
    }
}

/// The rive choice while a lone Froe processes; the toast while a cask is
/// planned; what the plan takes.
fn show_choices(bench: &Bench, dom: &mut Dom) {
    let kind = bench.draft.as_ref().map(|(draft, _)| draft.kind);
    let riving = kind.is_none() && bench.steps.iter().any(|s| s.tool == Tool::Froe);
    dom.set_flag("woodwork/rive_row", "hidden", !riving);
    let rive = if bench.rive_into == Blank::Billet {
        "1"
    } else {
        "0"
    };
    dom.set("woodwork/rive_into", "value", rive);
    let cask = kind == Some(ItemKind::Cask);
    dom.set_flag("woodwork/toast_row", "hidden", !cask);
    dom.set(
        "woodwork/toast",
        "value",
        &(bench.toast as usize).to_string(),
    );
    let needs = kind.and_then(needs_words).unwrap_or_default();
    dom.set_text("woodwork/needs", needs);
}
