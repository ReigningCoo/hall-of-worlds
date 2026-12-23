//! The room a person's foot takes up: rounded behind at the heel, narrow at the arch,
//! broadest at the ball, blunt across the toes, and sloping down from the instep to them.
//! The bare foot (`body/person/foot.rs`) is drawn inside it, and shoes and foot armour
//! are made round it (`armour/feet`'s `Last`).

/// Along the foot from the back of the heel (0) to the tips of the toes (1): half its
/// width as a share of the broadest, then its top and its underside as shares of the
/// ankle's height.
const SECTIONS: [[f32; 4]; 12] = [
    [0.0, 0.0, 0.4, 0.04],
    [0.03, 0.42, 0.66, -0.08],
    [0.09, 0.66, 0.9, -0.1],
    [0.18, 0.76, 1.0, -0.1],
    [0.3, 0.77, 1.0, -0.1],
    [0.42, 0.79, 0.94, -0.1],
    [0.56, 0.9, 0.75, -0.1],
    [0.7, 1.0, 0.55, -0.1],
    [0.82, 0.98, 0.42, -0.08],
    [0.92, 0.86, 0.36, -0.07],
    [0.975, 0.62, 0.31, -0.05],
    [1.0, 0.0, 0.22, -0.02],
];

#[derive(Clone, Copy, Debug)]
pub(in crate::item_art) struct FootShape {
    /// The back of the heel and the tips of the toes, along z.
    pub(in crate::item_art) heel: f32,
    pub(in crate::item_art) toes: f32,
    /// How high the ankle is.
    pub(in crate::item_art) ankle: f32,
    /// Half as wide as it is at its broadest.
    pub(in crate::item_art) half: f32,
}

impl FootShape {
    /// How far out the ankle's radius makes the foot at its broadest.
    pub(in crate::item_art) fn half_of(ankle_radius: f32) -> f32 {
        ankle_radius * 1.3
    }

    /// How far along z this share of the foot from its heel is.
    pub(in crate::item_art) fn along(&self, share: f32) -> f32 {
        self.heel + (self.toes - self.heel) * share
    }

    /// Half its width, its top and its underside this share of the way along it.
    pub(in crate::item_art) fn sides(&self, share: f32) -> [f32; 3] {
        let next = (SECTIONS.iter())
            .position(|section| section[0] >= share)
            .unwrap_or(SECTIONS.len() - 1)
            .max(1);
        let (from, to) = (SECTIONS[next - 1], SECTIONS[next]);
        let t = ((share - from[0]) / (to[0] - from[0])).clamp(0.0, 1.0);
        let at = |which: usize| from[which] + (to[which] - from[which]) * t;
        [at(1) * self.half, at(2) * self.ankle, at(3) * self.ankle]
    }

    /// The half width, half height and middle height of an oval this far off it all
    /// round, at `z`.
    pub(in crate::item_art) fn section(&self, z: f32, off: f32) -> (f32, f32, f32) {
        // Drawn out to its own ends, so it closes there as roundly as the foot does.
        let long = self.toes - self.heel + 2.0 * off;
        let all = (z - self.heel + off) / long;
        let [wide, top, under] = self.sides(all);
        let from_middle = (2.0 * all - 1.0).abs().min(1.0);
        let off = off * (1.0 - from_middle.powi(8)).sqrt();
        (wide + off, (top - under) / 2.0 + off, (top + under) / 2.0)
    }
}
