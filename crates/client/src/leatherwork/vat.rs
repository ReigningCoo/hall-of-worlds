//! The Tannery's Vat beside the row: while the panel is open at a Tannery
//! (faced, or a town's) the server is asked what soaks in it
//! (`BenchAsk::Vat`), again after every tanning, and its answer
//! (`BenchNews::Vat`) is listed under the steps: each hide by the leather
//! it gives and how long is left by the world's clock, counting down.
//! Take out takes every ready one, as leather.

use bevy::prelude::*;
use shared::id::Id;
use shared::leatherwork::VatAsk;
use shared::protocol::{BenchAsk, BenchNews, ClientMessage, ServerMessage};
use shared::tanning::{Soaking, VAT_HIDES};

use super::bench::Bench;
use super::here::Shop;
use super::tools::FORM;
use crate::common::ServerClock;
use crate::connection::{FromServer, ToServer};
use crate::dom::{Dom, UiEvent, UiValue};

/// What the server said of a Vat: which (a Tannery's cell, or `None` for a
/// town's), its hides and the world's game minute when told.
pub(super) type Told = (Option<(i64, i64)>, Vec<Soaking>, u64);

/// What the server last said soaks in the Vat at hand.
#[derive(Resource, Default, Debug)]
pub(super) struct Vat {
    /// The Vat asked about: a Tannery's cell, or `None` for a town's; none
    /// asked while there is no Vat (or it must be asked again).
    pub(super) asked: Option<Option<(i64, i64)>>,
    /// The Vat told of, its hides and the world's game minute when told.
    pub(super) told: Option<Told>,
}

impl Vat {
    /// The hides told of in the Vat at hand.
    pub(super) fn hides(&self) -> &[Soaking] {
        match (&self.told, self.asked) {
            (Some((at, hides, _)), Some(asked)) if *at == asked => hides,
            _ => &[],
        }
    }

    /// Whether another hide goes in (as far as the client knows).
    pub(super) fn has_room(&self) -> bool {
        self.hides().len() < VAT_HIDES
    }

    /// Asks again on the next frame (after a tanning).
    pub(super) fn ask_again(&mut self) {
        self.asked = None;
    }
}

/// Asks after the Vat at hand when it changes, and forgets it when there
/// is none.
pub(super) fn ask_vat(
    bench: Res<Bench>,
    shop: Res<Shop>,
    mut vat: ResMut<Vat>,
    mut to_server: MessageWriter<ToServer>,
) {
    if !bench.is_open() || !shop.0.has_vat() {
        if vat.asked.is_some() {
            vat.asked = None;
        }
        return;
    }
    let at = shop.0.tannery;
    if vat.asked != Some(at) {
        vat.asked = Some(at);
        let ask = VatAsk {
            bench: at,
            take: false,
        };
        to_server.write(ToServer(ClientMessage::Bench(BenchAsk::Vat(ask))));
    }
}

/// Keeps what the server says soaks in a Vat.
pub(super) fn read_vat(mut from_server: MessageReader<FromServer>, mut vat: ResMut<Vat>) {
    for FromServer(message) in from_server.read() {
        if let ServerMessage::Bench(BenchNews::Vat { bench, hides, now }) = message {
            vat.told = Some((*bench, hides.clone(), *now));
        }
    }
}

/// Take out: every ready hide out of the Vat at hand, as leather.
pub(super) fn answer_vat(
    mut events: MessageReader<UiEvent>,
    vat: Res<Vat>,
    mut to_server: MessageWriter<ToServer>,
) {
    for event in events.read() {
        if event.id.parts() != (FORM, "take") || event.value != UiValue::Pressed {
            continue;
        }
        if let Some(at) = vat.asked {
            let ask = VatAsk {
                bench: at,
                take: true,
            };
            to_server.write(ToServer(ClientMessage::Bench(BenchAsk::Vat(ask))));
        }
    }
}

/// The game minute now: the world's clock, or what the server said when it
/// told of the Vat.
fn minute_now(clock: &ServerClock, vat: &Vat) -> u64 {
    match clock.minutes > 0.0 {
        true => clock.minutes as u64,
        false => vat.told.as_ref().map_or(0, |(_, _, now)| *now),
    }
}

/// Lists the Vat's hides under the steps, once a second (the clock moves),
/// with Take out shown while one is ready.
pub(super) fn show_vat(
    bench: Res<Bench>,
    (shop, vat, clock): (Res<Shop>, Res<Vat>, Res<ServerClock>),
    time: Res<Time>,
    mut shown: Local<Option<(String, bool, bool)>>,
    mut last: Local<f64>,
    mut dom: Dom,
) {
    if !bench.is_open() {
        *shown = None;
        return;
    }
    let now_secs = time.elapsed_secs_f64();
    if !(vat.is_changed() || shop.is_changed() || bench.is_changed() || now_secs - *last >= 1.0) {
        return;
    }
    *last = now_secs;
    let here = shop.0.has_vat();
    let minute = minute_now(&clock, &vat);
    let hides = vat.hides();
    let words = match hides {
        [] => "Nothing soaking.".to_owned(),
        hides => (hides.iter())
            .map(|hide| hide_line(hide, minute))
            .collect::<Vec<_>>()
            .join("\n"),
    };
    let ready = hides.iter().any(|hide| hide.is_ready(minute));
    let now = (words, here, ready);
    if shown.as_ref() == Some(&now) {
        return;
    }
    dom.set_flag(&format!("{FORM}/vat_box"), "hidden", !here);
    dom.set_text(&format!("{FORM}/vat"), &now.0);
    dom.set_flag(&format!("{FORM}/take"), "disabled", !ready);
    *shown = Some(now);
}

/// "Cow Leather: ready in 2 h 5 min", "Cow Suede: ready", "Spoilt hide".
pub(super) fn hide_line(hide: &Soaking, minute: u64) -> String {
    let name = match hide.leather(None, || Id::stand_in(0)).first() {
        Some(leather) => leather.name(),
        None => return "A spoilt hide: it gives nothing".to_owned(),
    };
    match hide.minutes_left(minute) {
        0 => format!("{name}: ready"),
        left => format!("{name}: ready in {}", duration(left)),
    }
}

/// "2 days 3 h", "5 h 10 min", "45 min".
fn duration(minutes: u64) -> String {
    let (days, hours, mins) = (minutes / 1440, minutes / 60 % 24, minutes % 60);
    match (days, hours) {
        (0, 0) => format!("{mins} min"),
        (0, _) => format!("{hours} h {mins} min"),
        (1, _) => format!("1 day {hours} h"),
        _ => format!("{days} days {hours} h"),
    }
}
