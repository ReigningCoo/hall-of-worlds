//! Its eyes, mouth, nostrils and gills: a gill cover's edge, or a shark's slits; and a
//! shark's teeth.

use bevy::prelude::*;

use super::super::Shaped;
use super::super::details::{on_both, outwards, shade};
use super::super::reptiles::eye::{self, Eye};
use super::Line;
use super::kinds::Is;

const DARK: [u8; 3] = [26, 22, 22];
const TOOTH: [u8; 3] = [236, 232, 220];

pub(super) fn build(details: &mut Shaped, line: &Line, coat: [u8; 3]) {
    let (skin, face, deep) = (line.skin(), &line.kind.face, line.deep);
    let (at, out) = skin.on(face.eye.into());
    let shark = line.kind.is == Is::Shark;
    let eye = Eye {
        at,
        out,
        ahead: line.axes.along,
        half: face.eye_half * deep,
        iris: face.iris,
        lids: shade(coat, if shark { 0.6 } else { 0.5 }),
        slit: false,
    };
    eye::build(details, &eye);
    let mouth: Vec<Vec2> = face.mouth.iter().map(|&place| place.into()).collect();
    let thin = deep * if shark { 0.02 } else { 0.016 };
    let line_of_mouth = skin.strip(&mouth, |t| thin * (0.5 + t.min(0.5)), deep * 0.012);
    details.add_smooth(on_both(line_of_mouth));
    let nostril = skin.dome(face.nostril.into(), deep * 0.018, [deep * 0.008; 2], 5);
    details.add_smooth(on_both(nostril));
    details.paint(DARK);
    let [top, bottom] = face.gill;
    for &along in face.gills {
        const STEPS: usize = 8;
        let place = |step: usize| {
            let t = step as f32 / STEPS as f32;
            let bow = 1.0 - (2.0 * t - 1.0).powi(2);
            Vec2::new(along - face.bowed * bow, top + (bottom - top) * t)
        };
        let path: Vec<Vec2> = (0..=STEPS).map(place).collect();
        let half = |t: f32| deep * 0.02 * (0.35 + (t * std::f32::consts::PI).sin());
        details.add_smooth(on_both(skin.strip(&path, half, deep * 0.01)));
    }
    details.paint(shade(coat, 0.4));
    if shark {
        details.add_hard(on_both(teeth(line, &mouth)));
        details.paint(TOOTH);
    }
}

/// Down from the upper jaw, along the mouth's front half.
fn teeth(line: &Line, mouth: &[Vec2]) -> Vec<super::super::Triangle> {
    const TEETH: usize = 9;
    let skin = line.skin();
    let place = |t: f32| {
        let on = t * (mouth.len() - 1) as f32;
        let from = (on as usize).min(mouth.len() - 2);
        mouth[from].lerp(mouth[from + 1], on - from as f32)
    };
    let (off, long) = (line.deep * 0.016, line.deep * 0.055);
    (0..TEETH)
        .map(|tooth| {
            let t = 0.2 + 0.76 * tooth as f32 / (TEETH - 1) as f32;
            let [a, b] = [-0.04, 0.04].map(|to| skin.on(place((t + to).min(1.0))).0);
            let (at, out) = skin.on(place(t));
            let down = out.cross(b - a).normalize_or(Vec3::NEG_Y);
            let down = if down.y > 0.0 { -down } else { down };
            outwards(
                [a + out * off, b + out * off, at + down * long + out * off],
                out,
            )
        })
        .collect()
}
