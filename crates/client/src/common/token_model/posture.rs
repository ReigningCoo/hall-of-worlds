//! How a creature carries itself, over whatever it is doing.

/// Turns from standing straight, in radians: none of them by default.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Posture {
    /// The trunk leaning forwards, and how much of that the neck takes back to look
    /// ahead (1 all of it).
    pub lean: f32,
    pub head_up: f32,
    /// Each thigh raised with the knee bent under it.
    pub knees: f32,
    /// The arms, while nothing is done with them: out from the sides, forwards, and
    /// bent at the elbow.
    pub arms_out: f32,
    pub arms_forward: f32,
    pub elbows: f32,
}
