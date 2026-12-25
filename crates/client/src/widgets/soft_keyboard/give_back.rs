//! When the browser's hidden input gives the keys back to the game. Any click,
//! or finger or button let go, over a text box focuses it, whether or not the
//! game then gives that box the keyboard; and the box may lose it later.

/// How many frames the input may have the keys with no box wanting them: the
/// game may only hear of the tap that focused it a frame later.
const GRACE: u8 = 3;

/// Whether a box wanted the keys last frame, and for how many frames the
/// input has had them for nothing.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Default)]
pub struct GiveBack {
    wanted: bool,
    idle: u8,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
impl GiveBack {
    /// Each frame: whether to give the keys back now. `wanted`: a box that can
    /// be typed in has the keyboard; `focused`: the input has the keys.
    pub fn now(&mut self, wanted: bool, focused: bool) -> bool {
        let lost = std::mem::replace(&mut self.wanted, wanted) && !wanted;
        if wanted || !focused {
            self.idle = 0;
            return false;
        }
        self.idle += 1;
        let give = lost || self.idle > GRACE;
        if give {
            self.idle = 0;
        }
        give
    }
}

#[cfg(test)]
mod tests;
