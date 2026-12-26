//! Horns, by their shape.

/// Horns on the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Horns {
    None,
    /// Short and swept back, as a goat's or a kobold's.
    Back,
    /// Out to the sides and curving up, as a bull's.
    Bull,
    /// Long, out to the sides and sweeping up at the tips, slender: a highland
    /// cow's.
    Upturned,
    /// Out to the sides, then curving forwards, thick: a highland bull's.
    Forward,
    /// Coiled back, down and round beside the face, ridged: a ram's.
    Spiral,
    /// Long, out to the sides and sweeping back in a crescent, the tips rising a
    /// little: a water buffalo's.
    Sweep,
    /// Two long horns sweeping straight back from behind the eyes, their tips
    /// rising: a dragon's.
    Dragon,
    /// One horn, from the front of the head curving up and forwards: a
    /// rhinoceros beetle's.
    Beetle,
}
