//! The right of the panel: Start (Stop while it runs), the count with `|<`
//! `<` `>` `>|` (once, one fewer, one more, as many as the ingredients allow),
//! Clear (every step and what is in them out; greyed while running), and
//! what one run would make: the product's frame (it can't be picked up)
//! at its least quality, its name, the chance, and each effect, Unknown until
//! it is known on every herb that gives to it (`shared::alchemy::preview`).

use bevy::prelude::*;
use shared::alchemy::{AlchemySkills, Known, OrderRefused, preview, steps_allowed};
use shared::companion::Task;
use shared::crafting_bench::Craft;
use shared::protocol::ClientMessage;

use super::bench::{Bench, Running};
use super::boxes::FORM;
use super::markup::{AT_BENCH, NONE_KNOWN, WORDS};
use super::rows::known_apparatus;
use super::words::{chance_words, effect_words, product_item, product_name, refused_words};
use crate::character::CharacterSheet;
use crate::common::companions::OwnCompanions;
use crate::common::{BenchHere, HerbTable};
use crate::connection::ToServer;
use crate::craft_panel::{Workers, press_count, show_buttons, space_shown, work_ask};
use crate::dom::{Dom, SlotShown, UiEvent, UiValue};
use crate::inventory::Carried;

/// The product's frame.
#[derive(Component)]
pub(super) struct ProductSlot;

/// Start, Stop, Clear and the count's buttons.
pub(super) fn answer_panel(
    mut events: MessageReader<UiEvent>,
    (mut bench, mut workers): (ResMut<Bench>, ResMut<Workers>),
    (carried, sheet, table): (Res<Carried>, Res<CharacterSheet>, Res<HerbTable>),
    here: Res<BenchHere>,
    time: Res<Time>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        let ("alchemy", name) = event.id.parts() else {
            continue;
        };
        if workers.press(event, FORM) {
            continue;
        }
        if event.value != UiValue::Pressed {
            continue;
        }
        let most = workers.most(FORM, bench.most_runs(&carried.0));
        if press_count(name, &mut bench.count, most) {
            continue;
        }
        match name {
            "start" if bench.is_running() => {
                to_server.write(ToServer(ClientMessage::CancelAbility));
            }
            "start" if let Some(who) = workers.of(FORM) => {
                if bench.steps.is_empty() {
                    continue;
                }
                let order = bench.order(bench.count, here.at());
                let task = Task::Alchemy(Box::new(order));
                to_server.write(ToServer(work_ask(who, here.at(), task)));
            }
            "start" => {
                let skills = AlchemySkills::of(&sheet.0.skills);
                let Ok(checked) = bench.check(&carried.0, &table.0, skills, &here) else {
                    continue;
                };
                if bench.missing_any(&carried.0) {
                    continue;
                }
                let order = bench.order(bench.count.min(most), here.at());
                to_server.write(ToServer(ClientMessage::Alchemy(order)));
                bench.made = None;
                let now = time.elapsed_secs_f64();
                bench.running = Some(Running::asked(now, checked.planned));
            }
            "clear" if !bench.is_running() => bench.clear(),
            _ => {}
        }
    }
}

/// Says what the process would make, whenever it, what is carried or the
/// skills change.
pub(super) fn show_side(
    bench: Res<Bench>,
    (carried, sheet, table): (Res<Carried>, Res<CharacterSheet>, Res<HerbTable>),
    here: Res<BenchHere>,
    mut product: Query<&mut SlotShown, With<ProductSlot>>,
    added: Query<(), Added<ProductSlot>>,
    (owned, mut workers): (Res<OwnCompanions>, ResMut<Workers>),
    mut dom: Dom,
) {
    let changed = bench.is_changed() || carried.is_changed() || sheet.is_changed();
    let changed = changed || here.is_changed() || table.is_changed();
    let changed = changed || owned.is_changed() || workers.is_changed();
    if !bench.is_open() || !(changed || !added.is_empty()) {
        return;
    }
    if owned.is_changed() || !added.is_empty() {
        workers.show(&mut dom, FORM, &owned);
    }
    let skills = AlchemySkills::of(&sheet.0.skills);
    let known = known_apparatus(&sheet.0.skills);
    dom.set_text(
        "alchemy/words",
        if known.is_empty() { NONE_KNOWN } else { WORDS },
    );
    let allowed = steps_allowed(skills.alchemy_percent());
    let steps = bench.steps.len();
    dom.set_text(
        "alchemy/steps",
        format!("Steps: {steps} ({allowed} allowed; each past that halves the chance)"),
    );
    let most = workers.most(FORM, bench.most_runs(&carried.0));
    let checked = bench.check(&carried.0, &table.0, skills, &here);
    let at_bench = here
        .tools()
        .is_some_and(|tools| tools.craft == Craft::Alchemy);
    dom.set_flag("alchemy/at_bench", "hidden", !at_bench);
    dom.set_text("alchemy/at_bench", AT_BENCH);
    let missing = bench.missing_any(&carried.0);
    let own = checked.is_ok() && !missing;
    let running = (
        bench.is_running(),
        workers.ready(FORM, own, !bench.steps.is_empty()),
    );
    show_buttons(&mut dom, FORM, (bench.count, most), running);
    let item = checked.as_ref().ok().and_then(|c| product_item(&c.planned));
    for mut shown in &mut product {
        let stack = item.as_ref().map(|item| (item, item.count()));
        let new = space_shown(stack, Handle::default(), None);
        let new = SlotShown { icon: None, ..new };
        shown.set_if_neq(new);
    }
    match &checked {
        _ if missing => {
            dom.set_text(
                "alchemy/product_name",
                "Something is missing: shown in red.",
            );
            dom.set_text("alchemy/chance", "");
            dom.set_text("alchemy/effects", "");
        }
        Ok(checked) => {
            let known = Known {
                herbs: &sheet.0.herbs,
                fungi: &sheet.0.fungi,
            };
            let seen = preview(&checked.planned, known);
            dom.set_text("alchemy/product_name", product_name(&checked.planned));
            dom.set_text("alchemy/chance", chance_words(checked.planned.chance));
            dom.set_text("alchemy/effects", effect_words(&seen));
        }
        Err(why) => {
            let empty = matches!(why, OrderRefused::Rules(shared::alchemy::Refused::Empty));
            let words = if empty {
                "Add a step."
            } else {
                refused_words(*why)
            };
            dom.set_text("alchemy/product_name", words);
            dom.set_text("alchemy/chance", "");
            dom.set_text("alchemy/effects", "");
        }
    }
}
