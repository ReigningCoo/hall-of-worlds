//! A cloak: held at the neck by a cord and a brooch, over the shoulders close to the
//! neck, then down the back behind the arms in soft folds. Behind them, so that arms
//! never swing through it, and outside whatever is worn, armour too.

use std::f32::consts::PI;

use bevy::prelude::*;

use super::shape::Wear;
use crate::item_art::armour::neck::Around;
use crate::item_art::armour::surface::grid;
use crate::item_art::armour::{Model, Stuff, plate};
use crate::item_art::body::{blob, limb};

/// Off the neck where it hangs from.
const ROUND_NECK: f32 = 16.0;
/// How far round from the front each of its front corners is, at the neck.
const OPEN: f32 = 0.5;
/// Off the body, at the least, over torso armour.
const OVER_ARMOUR: f32 = 26.0;
/// How far down it lies on the shoulders, in shares of its length.
const ON_SHOULDERS: f32 = 0.15;
/// How deep its folds are at the hem, and how many each side.
const FOLD: f32 = 10.0;
const FOLDS: f32 = 3.0;
/// How much further back it hangs for each millimetre down, clear of full skirts.
const FALLS_BACK: f32 = 0.1;

const ROWS: usize = 16;
const COLUMNS: usize = 32;

impl Wear<'_> {
    pub fn cloak(&self, model: &mut Model) {
        let armoured = (self.wearer()).is_some_and(|wearer| wearer.covered.torso);
        let off = match (armoured, self.wearer()) {
            (true, _) => OVER_ARMOUR,
            // Over a hood's cape, and that over a shawl.
            (false, Some(_)) => self.drape_off() + 16.0,
            (false, None) => self.drape_off(),
        };
        let hem = self.cloak_hem();
        let around = self.around();
        let point = |u: f32, v: f32| {
            let point = self.cloak_point(&around, (off, hem), u * 2.0 - 1.0, v);
            around.clear(point, off, &|along| self.drape_arm(along))
        };
        let surface = |u: f32, v: f32| (point(u, v), out_of(&point, u, v));
        plate(
            model.of(Stuff::Main),
            &grid(&surface, ROWS, COLUMNS),
            self.thick,
            false,
        );
        // The cord between its corners, and the brooch on it.
        let cord: Vec<(Vec3, f32)> = [-OPEN, -OPEN / 2.0, 0.0, OPEN / 2.0, OPEN]
            .map(|angle| (self.neck_top(angle, off.max(ROUND_NECK) + 3.0), 4.0))
            .to_vec();
        limb(model.of(Stuff::Shade), &cord);
        blob(
            model.of(Stuff::Rivet),
            cord[2].0,
            Vec3::new(13.0, 13.0, 7.0),
        );
    }

    /// To the calf; above a tail, which comes out below it.
    fn cloak_hem(&self) -> f32 {
        let calf = self.hem(Self::between(self.ankle(), self.knee(), 0.5));
        match self.wearer().and_then(|wearer| wearer.tail) {
            Some((root, thick)) => calf.max(root.y + thick + 30.0),
            None => calf,
        }
    }

    /// A point on it: `across` from -1, its edge on the body's right, to 1, and `down`
    /// from 0 at the neck to 1 at its hem.
    fn cloak_point(&self, around: &Around, (off, hem): (f32, f32), across: f32, down: f32) -> Vec3 {
        let top = self.neck_top(PI - across * (PI - OPEN), ROUND_NECK);
        // Over the shoulder inside any pauldron.
        let out = Self::between(around.base_across(), around.shoulder_half(), 0.45);
        let over = around.over_shoulder(PI - across * 1.75, out, off);
        if down < ON_SHOULDERS {
            return top.lerp(over, down / ON_SHOULDERS);
        }
        let share = (down - ON_SHOULDERS) / (1.0 - ON_SHOULDERS);
        let high = self.shoulder() - 60.0;
        let height = Self::between(high, hem.min(high - 100.0), share);
        let fallen = high - height;
        let back = [self.chest(), self.waist(), self.hip()]
            .map(|height| -around.trunk(PI, height, off).z)
            .into_iter()
            .fold(0.0, f32::max);
        let fold = FOLD * share * (across * FOLDS * 2.0 * PI).cos();
        let hangs = Vec3::new(
            across * (around.shoulder_half() * 0.95 + fallen * 0.12),
            height,
            // Its edges come a little forwards round the arms.
            -back - fallen * FALLS_BACK + across * across * 45.0 - fold,
        );
        let settled = (share / 0.2).min(1.0);
        over.lerp(hangs, settled * settled * (3.0 - 2.0 * settled))
    }
}

/// The way out from a cloak at a place on it: away from the body, which its
/// folds are always behind or beside.
fn out_of(point: &impl Fn(f32, f32) -> Vec3, u: f32, v: f32) -> Vec3 {
    const STEP: f32 = 0.01;
    let (u0, u1) = ((u - STEP).max(0.0), (u + STEP).min(1.0));
    let (v0, v1) = ((v - STEP).max(0.0), (v + STEP).min(1.0));
    let across = point(u1, v) - point(u0, v);
    let down = point(u, v1) - point(u, v0);
    // From its right edge to its left (+x) and down: that is out behind it.
    across.cross(down).normalize_or(Vec3::NEG_Z)
}
