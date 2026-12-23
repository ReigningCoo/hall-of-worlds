//! What hangs rather than holds its shape: mail and ring mail, padding and the arming
//! vest, buff leather, and their short sleeves. Each goes right round the body.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;
use shared::armour::torso::{Quilting, TorsoBody, TorsoForm, Weave};
use shared::body::{Frame, Side};
use shared::material::Material;

use super::ROWS;
use super::shell::{Shell, Span};
use crate::item_art::armour::arms::{Arm, capped_sleeve};
use crate::item_art::armour::marks::{rings, seam};
use crate::item_art::armour::surface::{
    ROUND, YOKE_ROWS, grid, lines, over_shoulders, patch, studs,
};
use crate::item_art::armour::{Model, Stuff, plate};

/// How far mail, padding and the vest stand off the skin.
pub(super) const MAIL_OUT: f32 = 12.0;
const PADDED_OUT: f32 = 15.0;
const VEST_OUT: f32 = 6.0;
/// How far off the neck their openings are.
const NECK_OPEN: f32 = 18.0;

pub(super) fn round_shell(frame: &Frame, out: f32, hem: f32) -> Shell<'_> {
    Shell {
        frame,
        span: Span::Round,
        out,
        breast: None,
        hem,
        reach: None,
        shoulders: true,
    }
}

/// A shell right round, raised in places by `puff`, `thick` millimetres.
pub(super) fn wrap(
    model: &mut Model,
    stuff: Stuff,
    shell: &Shell,
    thick: f32,
    puff: &dyn Fn(f32, f32) -> f32,
) {
    let surface = |u: f32, v: f32| {
        let (point, out) = shell.at(u, v);
        (point + out * puff(u, v), out)
    };
    plate(
        model.of(stuff),
        &grid(&surface, ROWS * 2, ROUND),
        thick,
        false,
    );
    if shell.span == Span::Round && shell.shoulders {
        let over = |u: f32, v: f32| yoke(shell.frame, surface(u, 1.0).0, u, v);
        plate(
            model.of(stuff),
            &grid(&over, YOKE_ROWS, ROUND),
            thick,
            false,
        );
    }
}

/// On from the top of a shell (`edge`, `u` round it) over the shoulders to round the neck.
fn yoke(frame: &Frame, edge: Vec3, u: f32, v: f32) -> (Vec3, Vec3) {
    let neck = frame.neck as f32 + NECK_OPEN;
    let angle = u * TAU;
    let base = frame.neck_base as f32;
    let inner = Vec3::new(neck * angle.cos(), base, neck * angle.sin());
    over_shoulders(edge, inner, v)
}

/// A short sleeve round the top of each arm, as far as the middle of the upper arm,
/// with rows of rings if it is mail.
pub(super) fn sleeves(model: &mut Model, stuff: Stuff, frame: &Frame, (out, ringed): (f32, bool)) {
    for side in Side::BOTH {
        let arm = Arm {
            frame,
            side,
            bend: 0.0,
        };
        let to = arm.elbow() / 2.0;
        capped_sleeve(model.arm_of(stuff), &arm, to, &|_| out, (24, 3.0));
        if ringed {
            let round = |u: f32, v: f32| arm.over(u, v, out, to);
            let shade = model.arm_of(Stuff::Shade);
            rings(shade, &round, to + arm.skin(0.0) / 2.0);
        }
    }
}

/// A mail shirt: rings shaded in rows, a brass border if it has one, and Japanese mail
/// sewn on cloth.
pub(super) fn add_mail(model: &mut Model, form: &TorsoForm, frame: &Frame, out: f32) {
    let shell = round_shell(frame, out, 10.0);
    let japanese = matches!(
        form.body,
        TorsoBody::Mail {
            weave: Weave::Japanese,
            ..
        }
    );
    let surface = |u: f32, v: f32| shell.at(u, v);
    if japanese {
        wrap(model, Stuff::Cloth, &shell, 2.0, &|_, _| 0.0);
        let net = Shell {
            out: out + 1.5,
            ..shell
        };
        let net_surface = |u: f32, v: f32| net.at(u, v);
        lines(model, &net_surface, 16, 0.0);
        for column in 0..32 {
            let u = column as f32 / 32.0;
            patch(
                model,
                Stuff::Shade,
                &net_surface,
                (u - 0.003, u + 0.003),
                (0.0, 1.0),
                0.0,
                0.8,
            );
        }
    } else {
        wrap(model, Stuff::Main, &shell, 3.0, &|_, _| 0.0);
        let shade = model.of(Stuff::Shade);
        rings(shade, &surface, shell.top(0.0) - shell.bottom(0.0));
        let over = |u: f32, v: f32| yoke(frame, surface(u, 1.0).0, u, v);
        rings(shade, &over, frame.shoulder_half as f32 * 0.6);
    }
    if form.trim.is_some() {
        patch(
            model,
            Stuff::Trim,
            &surface,
            (0.0, 1.0),
            (0.0, 0.05),
            1.5,
            2.5,
        );
    }
    if form.sleeves() {
        sleeves(
            model,
            if japanese { Stuff::Cloth } else { Stuff::Main },
            frame,
            (10.0, !japanese),
        );
    }
}

/// Rings sewn flat on a leather coat, in rows.
pub(super) fn add_ring_mail(model: &mut Model, form: &TorsoForm, frame: &Frame) {
    let shell = round_shell(frame, MAIL_OUT, 5.0);
    wrap(model, Stuff::Backing, &shell, 3.0, &|_, _| 0.0);
    let surface = |u: f32, v: f32| shell.at(u, v);
    studs(model, Stuff::Main, &surface, (10, 34), 2.5, 4.5);
    if form.sleeves() {
        sleeves(model, Stuff::Backing, frame, (10.0, false));
    }
}

/// How padding puffs up between its stitching.
fn quilted(quilting: Quilting) -> impl Fn(f32, f32) -> f32 {
    move |u: f32, v: f32| {
        let (across, down) = (u * 40.0 * PI, v * 9.0 * PI);
        3.0 * match quilting {
            Quilting::Channels => across.sin().abs(),
            Quilting::Squares => (across.sin() * down.sin()).abs(),
            Quilting::Diamonds => ((across + down).sin() * (across - down).sin()).abs(),
            Quilting::Laminated => 0.0,
        }
    }
}

/// A padded jack, linothorax, coir armour or arming vest: thick cloth puffed between
/// its stitching, with painted borders on laminated linen.
pub(super) fn add_padded(model: &mut Model, form: &TorsoForm, frame: &Frame) {
    let TorsoBody::Padded { quilting, .. } = form.body else {
        return;
    };
    let (out, thick) = if form.vest {
        (VEST_OUT, 6.0)
    } else {
        (PADDED_OUT, 10.0)
    };
    let shell = round_shell(frame, out, 0.0);
    let stuff = if form.material == Material::Coir {
        Stuff::Main
    } else {
        Stuff::Cloth
    };
    wrap(model, stuff, &shell, thick, &quilted(quilting));
    let surface = |u: f32, v: f32| shell.at(u, v);
    if quilting == Quilting::Laminated {
        for v in [(0.0, 0.07), (0.93, 1.0)] {
            patch(
                model,
                Stuff::Trim,
                &surface,
                (0.0, 1.0),
                v,
                thick / 2.0,
                1.0,
            );
        }
    }
    // Closed down the front.
    seam(model.of(Stuff::Shade), &surface, 0.25, 0.01, thick / 2.0);
    if form.sleeves() {
        sleeves(model, stuff, frame, (14.0, false));
    }
}

/// A buff jerkin: soft thick leather, hooked down the front.
pub(super) fn add_buff(model: &mut Model, frame: &Frame) {
    let shell = round_shell(frame, MAIL_OUT, 0.0);
    wrap(model, Stuff::Main, &shell, 4.0, &|_, _| 0.0);
    let surface = |u: f32, v: f32| shell.at(u, v);
    seam(model.of(Stuff::Shade), &surface, 0.25, 0.01, 2.0);
}
