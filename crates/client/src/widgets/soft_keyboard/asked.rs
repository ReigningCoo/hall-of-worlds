//! What Android's text input was last asked to hold. It takes a few frames to
//! do so, and until then still gives back what it held before, which is not
//! typing.

/// How many frames to wait for it. Something typed as soon as it holds what it
/// was asked to means that is never seen as it was asked.
const FRAMES: u8 = 10;

/// The writing asked for, what it held then, and the frames left to wait.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
#[derive(Debug, Default)]
pub struct Asked(Option<(String, String, u8)>);

#[cfg_attr(not(target_os = "android"), allow(dead_code))]
impl Asked {
    pub const fn nothing() -> Self {
        Self(None)
    }

    pub fn ask(&mut self, text: &str, held: &str) {
        self.0 = Some((text.to_owned(), held.to_owned(), FRAMES));
    }

    pub fn waiting(&self) -> bool {
        self.0.is_some()
    }

    /// Whether what it holds `now` comes after what was asked. Call it once a
    /// frame.
    pub fn done(&mut self, now: &str) -> bool {
        let Some((text, held, left)) = &mut self.0 else {
            return true;
        };
        if now != text {
            *left = left.saturating_sub(1);
            if now == held || *left > 0 {
                return false;
            }
        }
        self.0 = None;
        true
    }
}

#[cfg(test)]
mod tests;
