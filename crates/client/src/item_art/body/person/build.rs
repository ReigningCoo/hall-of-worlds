//! How each people and each sex is built: how much of the outline that worn things are
//! made to fit (`skin/outline.rs`) its body fills. Broad ones fill it, slight ones are
//! carved further in, so whatever is worn fits them all alike.

use shared::body::{Layout, People};
use shared::gender::Gender;

/// Shares of the outline, or of how thick a limb is as sleeves and hose take it to be:
/// never over 1 once all are multiplied out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::item_art::body) struct Build {
    /// Half its breadth, how far it stands out in front and how far behind, each at the
    /// hips, the waist, the chest and the shoulders.
    pub(in crate::item_art::body) across: [f32; 4],
    pub(in crate::item_art::body) front: [f32; 4],
    pub(in crate::item_art::body) back: [f32; 4],
    /// The slope from the neck to the shoulders: how full the trunk is where they are
    /// and at the neck's base.
    pub(in crate::item_art::body) slope: [f32; 2],
    pub(in crate::item_art::body) neck: f32,
    /// The upper arm with the round of the shoulder, the elbow, the forearm, the wrist.
    pub(in crate::item_art::body) arm: [f32; 4],
    /// The thigh, the knee, the calf, the ankle.
    pub(in crate::item_art::body) leg: [f32; 4],
    /// How deep the lines of the chest, belly and spine are beside a man's.
    pub(in crate::item_art::body) lines: f32,
    /// How deep the line under the chest is.
    pub(in crate::item_art::body) under: f32,
}

const PLAIN: Build = Build {
    across: [1.0; 4],
    front: [1.0; 4],
    back: [1.0; 4],
    slope: [0.92, 0.78],
    neck: 1.0,
    arm: [1.0; 4],
    leg: [1.0; 4],
    lines: 1.0,
    under: 1.0,
};

/// Broad in the shoulder and narrow in the hip.
const MAN: Build = Build {
    across: [0.97, 0.92, 1.0, 1.0],
    front: [1.0, 0.94, 0.86, 0.96],
    slope: [0.9, 0.76],
    ..PLAIN
};

/// Narrower and sloping in the shoulder, slim in the waist, broad in the hip.
const WOMAN: Build = Build {
    across: [1.0, 0.84, 0.92, 0.94],
    front: [0.95, 0.82, 1.0, 0.86],
    back: [1.0, 0.92, 0.88, 0.88],
    slope: [0.88, 0.72],
    neck: 0.86,
    arm: [0.84, 0.88, 0.86, 0.9],
    leg: [1.0, 0.94, 0.92, 0.92],
    lines: 0.45,
    under: 1.7,
};

/// What each people is beside a human.
const fn of_people(people: People) -> Build {
    match people {
        People::Human => PLAIN,
        // Round and soft.
        People::Halfling => Build {
            across: [1.0, 1.08, 0.94, 0.9],
            front: [1.1, 1.12, 0.95, 0.92],
            lines: 0.4,
            ..PLAIN
        },
        // A barrel, as deep as it is broad.
        People::Dwarf => Build {
            across: [1.06, 1.08, 1.0, 1.0],
            front: [1.12, 1.12, 1.08, 1.05],
            slope: [0.96, 0.84],
            neck: 1.1,
            ..PLAIN
        },
        People::Elf => Build {
            across: [0.93, 0.94, 0.93, 0.97],
            front: [0.95, 0.9, 0.9, 0.92],
            back: [0.95, 0.95, 0.92, 0.92],
            slope: [0.95, 0.9],
            neck: 0.86,
            arm: [0.94, 0.94, 0.92, 0.9],
            leg: [0.94, 0.92, 0.92, 0.9],
            lines: 0.7,
            ..PLAIN
        },
        // All shoulders, with none of it left for the waist.
        People::Orc => Build {
            across: [0.98, 1.0, 1.0, 1.0],
            front: [0.94, 0.9, 1.06, 1.05],
            back: [0.95, 1.0, 1.0, 1.0],
            slope: [0.95, 0.89],
            neck: 1.1,
            lines: 1.5,
            ..PLAIN
        },
        // Skin and bone with a little pot of a belly.
        People::Goblin => Build {
            across: [0.92, 0.9, 0.88, 0.96],
            front: [1.05, 1.15, 0.74, 0.8],
            back: [0.85, 0.85, 0.95, 1.0],
            slope: [0.95, 0.85],
            neck: 0.84,
            arm: [0.8, 0.98, 0.8, 0.9],
            leg: [0.82, 1.0, 0.82, 0.95],
            lines: 1.2,
            under: 0.4,
        },
        // Heavy all the way down.
        People::Giant => Build {
            across: [1.06, 1.05, 0.91, 0.94],
            front: [1.12, 1.12, 1.04, 1.0],
            slope: [0.97, 0.96],
            neck: 0.98,
            ..PLAIN
        },
        // Wiry, with no shoulders to speak of.
        People::Kobold => Build {
            across: [1.0, 0.92, 0.88, 0.88],
            front: [1.0, 1.0, 0.86, 0.84],
            back: [1.0, 0.95, 0.92, 0.9],
            slope: [0.92, 0.94],
            neck: 1.0,
            arm: [0.84, 0.98, 0.86, 0.92],
            leg: [0.98, 0.98, 0.9, 0.95],
            lines: 0.6,
            under: 0.3,
        },
        // Long and sleek, its back sloping up into its neck.
        People::Lizardfolk => Build {
            across: [1.04, 1.02, 0.97, 0.97],
            slope: [0.95, 0.94],
            neck: 1.1,
            lines: 0.7,
            under: 0.5,
            ..PLAIN
        },
        // A bull's neck and shoulders on a narrow waist.
        People::Minotaur => Build {
            across: [0.96, 0.97, 1.0, 1.0],
            front: [0.94, 0.92, 1.1, 1.06],
            slope: [1.0, 0.94],
            neck: 1.1,
            lines: 1.5,
            ..PLAIN
        },
        // A deep keel of a breast over slight hips, all softened by feathers.
        People::Birdfolk => Build {
            across: [0.95, 0.95, 0.94, 0.92],
            front: [0.94, 0.98, 1.12, 1.04],
            back: [0.95, 0.95, 0.92, 0.94],
            slope: [0.95, 0.96],
            neck: 0.96,
            arm: [0.9, 0.94, 0.9, 0.9],
            leg: [1.0, 0.92, 0.84, 0.86],
            lines: 0.2,
            under: 0.5,
        },
    }
}

impl Build {
    pub(in crate::item_art::body) fn of(layout: &Layout) -> Self {
        let sex = match layout.parts.sex {
            Gender::Male => MAN,
            Gender::Female => WOMAN,
            Gender::Neutral => MAN.with(&WOMAN, |man, woman| (man + woman) / 2.0),
        };
        // Both are beside a plain body, so what they share is taken out again.
        let all = of_people(layout.parts.people).with(&sex, |a, b| a * b);
        let all = all.with(&PLAIN, |all, plain| all / plain);
        Build {
            lines: all.lines,
            under: all.under,
            ..all.with(&PLAIN, |all, _| all.min(1.0))
        }
    }

    fn with(&self, other: &Self, mix: impl Fn(f32, f32) -> f32) -> Self {
        let all = |a: [f32; 4], b: [f32; 4]| std::array::from_fn(|at| mix(a[at], b[at]));
        Build {
            across: all(self.across, other.across),
            front: all(self.front, other.front),
            back: all(self.back, other.back),
            slope: std::array::from_fn(|at| mix(self.slope[at], other.slope[at])),
            neck: mix(self.neck, other.neck),
            arm: all(self.arm, other.arm),
            leg: all(self.leg, other.leg),
            lines: mix(self.lines, other.lines),
            under: mix(self.under, other.under),
        }
    }

    /// The shares of breadth, front and back this far up the spine.
    pub(in crate::item_art::body) fn trunk(&self, layout: &Layout, along: f32) -> [f32; 3] {
        let spine = &layout.spine;
        let places = [0, spine.waist.along, spine.chest.along, spine.shoulders];
        let places = places.map(|place| place as f32);
        [self.across, self.front, self.back].map(|shares| between(&places, &shares, along))
    }

    /// The share of an upper arm, `share` of the way down it, or below 1 further to the
    /// wrist at 2.
    pub(in crate::item_art::body) fn arm(&self, down: f32) -> f32 {
        between(&[0.6, 1.0, 1.35, 2.0], &self.arm, down)
    }

    /// The same of a leg, to the ankle at 2.
    pub(in crate::item_art::body) fn leg(&self, down: f32) -> f32 {
        between(&[0.6, 1.0, 1.35, 2.0], &self.leg, down)
    }
}

/// The value at a place between these, each at its own.
fn between(places: &[f32; 4], values: &[f32; 4], at: f32) -> f32 {
    let next = places.iter().position(|place| *place > at).unwrap_or(3);
    let from = next.max(1) - 1;
    let long = (places[from + 1] - places[from]).max(1.0e-3);
    let share = ((at - places[from]) / long).clamp(0.0, 1.0);
    values[from] + (values[from + 1] - values[from]) * share
}

#[cfg(test)]
mod tests;
