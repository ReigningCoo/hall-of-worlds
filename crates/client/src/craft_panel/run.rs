//! A process running on a crafting panel: the panel locks and its steps
//! wash out, then colour fills along them like a progress bar as each run
//! winds up (the server's `AbilityStarted`, kept in `common::OwnAbility`),
//! each step its share of the run's time, through black, white and gold to
//! the product's own colour. Each craft works out its steps' seconds and the
//! product's colour; drawing the wash and fill is here.

use bevy::prelude::*;
use shared::protocol::ClientMessage;

use super::octagon::Octagon;
use super::tool::GOLD;
use crate::common::OwnAbility;
use crate::connection::ToServer;

/// Over a step's picture while it runs: washed out, as black and white.
pub const WASH: Color = Color::srgba(0.9, 0.9, 0.88, 0.7);
/// How long a run asked for may go unstarted before a panel gives up, in
/// seconds, counted from when the player has time for it: the server says
/// nothing when what is carried no longer allows it.
pub const START_WAIT: f64 = 3.0;

/// A run under way: when it was asked for (by `Time`, to give up if the
/// server never starts it), whether the server has started a run, and what
/// one run makes (`P`, the craft's plan), as worked out on Start.
#[derive(Clone, Debug, PartialEq)]
pub struct Running<P> {
    pub asked: f64,
    pub started: bool,
    pub planned: Option<P>,
}

impl<P> Running<P> {
    /// A run asked for now.
    pub fn asked(now: f64, planned: P) -> Self {
        Self {
            asked: now,
            started: false,
            planned: Some(planned),
        }
    }

    /// Whether the server has left it unstarted too long, the player having
    /// had time for it since `free` (`common::TimeFree`).
    pub fn given_up(&self, now: f64, free: f64) -> bool {
        !self.started && now - self.asked.max(free) > START_WAIT
    }
}

/// Stop pressed: the run under way is called off (the server says when it
/// has been), or if it hasn't begun, taken back, and the panel is free again.
pub fn stop_run<P>(running: &mut Option<Running<P>>, to_server: &mut MessageWriter<ToServer>) {
    if running.as_ref().is_some_and(|run| !run.started) {
        *running = None;
        to_server.write(ToServer(ClientMessage::WithdrawAbility));
    }
    // Even then, in case it is beginning just now.
    to_server.write(ToServer(ClientMessage::CancelAbility));
}

/// The colour fill along step `step` of the panel in `form`.
#[derive(Component)]
pub struct Fill {
    pub form: &'static str,
    pub step: usize,
}

/// The wash over a step's picture of the panel in `form`.
#[derive(Component)]
pub struct Wash(pub &'static str);

/// A step's wash and fill, over its picture.
pub fn spawn_running(parent: &mut ChildSpawnerCommands, form: &'static str, step: usize) {
    let over = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100.0),
        height: percent(100.0),
        ..default()
    };
    let none = Octagon {
        share: 0.0,
        ..Octagon::new(Color::NONE, Color::NONE)
    };
    parent.spawn((over.clone(), none, Wash(form)));
    parent.spawn((over, none, Fill { form, step }));
}

/// How far through the run under way the clock is (0 to 1).
pub fn run_done(started: bool, own: &OwnAbility, now: f64) -> f32 {
    if !started || own.lands <= own.started {
        return 0.0;
    }
    ((now - own.started) / (own.lands - own.started)).clamp(0.0, 1.0) as f32
}

/// Washes the steps of the panel in `form` out while `running`, and fills
/// each by its share of `done`: `spans` gives each step (by its index) the
/// seconds of the steps run before it and its own.
pub fn paint_fill(
    (form, running, done): (&str, bool, f32),
    spans: &[(f32, f32)],
    product: Option<Color>,
    fills: &mut Query<(&Fill, &mut Octagon), Without<Wash>>,
    washes: &mut Query<(&Wash, &mut Octagon), Without<Fill>>,
) {
    let wash = Octagon {
        share: if running { 1.0 } else { 0.0 },
        ..Octagon::new(WASH, Color::NONE)
    };
    for (Wash(of), mut octagon) in washes.iter_mut() {
        if *of == form {
            octagon.set_if_neq(wash);
        }
    }
    let total: f32 = spans.iter().map(|(_, own)| own).sum();
    let colour = stage_colour(done, product.unwrap_or(GOLD)).with_alpha(0.55);
    for (fill, mut octagon) in fills.iter_mut() {
        if fill.form != form {
            continue;
        }
        let (before, length) = spans.get(fill.step).copied().unwrap_or((total, 1.0));
        let share = ((done * total - before) / length).clamp(0.0, 1.0);
        let now = Octagon {
            share: if running { share } else { 0.0 },
            ..Octagon::new(colour, Color::NONE)
        };
        octagon.set_if_neq(now);
    }
}

/// The fill's colour this far along a run (0 to 1): black, then white, then
/// gold, then the product's own colour.
pub fn stage_colour(done: f32, product: Color) -> Color {
    let stages = [Color::BLACK, Color::WHITE, GOLD, product];
    let along = done.clamp(0.0, 1.0) * (stages.len() - 1) as f32;
    let at = (along.floor() as usize).min(stages.len() - 2);
    let (from, to) = (stages[at].to_srgba(), stages[at + 1].to_srgba());
    let t = along - at as f32;
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Color::srgb(
        mix(from.red, to.red),
        mix(from.green, to.green),
        mix(from.blue, to.blue),
    )
}
