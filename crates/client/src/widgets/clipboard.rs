//! The system clipboard: what Ctrl+V pastes into a text box, and where Ctrl+C,
//! Ctrl+X and a Copy button put text. On desktops through `arboard`; in a
//! browser through its own clipboard, which answers a paste a frame or more
//! later (`arrived`), and may ask the player first. On Android through its
//! `ClipboardManager` (`clipboard/android.rs`), on iOS through `UIPasteboard`
//! (`clipboard/ios.rs`), as `arboard` has no side for them.

/// Does this with the system's clipboard, kept for as long as the game runs:
/// on Linux what was copied belongs to the program that copied it, and goes
/// when its last `Clipboard` does.
#[cfg(desktop)]
fn with_clipboard<T>(
    run: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
) -> Result<T, arboard::Error> {
    use std::cell::RefCell;

    thread_local! {
        static KEPT: RefCell<Option<arboard::Clipboard>> = const { RefCell::new(None) };
    }
    KEPT.with_borrow_mut(|kept| {
        let clipboard = match kept {
            Some(clipboard) => clipboard,
            None => kept.insert(arboard::Clipboard::new()?),
        };
        run(clipboard)
    })
}

/// What the clipboard holds as text, if anything, straight away. In a browser
/// this asks for it, and it comes from `arrived`.
#[cfg(desktop)]
pub(super) fn paste() -> Option<String> {
    match with_clipboard(|clipboard| clipboard.get_text()) {
        Ok(text) => Some(text),
        Err(error) => {
            bevy::log::debug!("Nothing to paste: {error}");
            None
        }
    }
}

/// Text asked for by `paste` that has come since: only ever in a browser.
#[cfg(desktop)]
pub(super) fn arrived() -> Option<String> {
    None
}

/// Puts this text on the clipboard; `false` if it couldn't.
#[cfg(desktop)]
pub fn copy_to_clipboard(text: &str) -> bool {
    match with_clipboard(|clipboard| clipboard.set_text(text)) {
        Ok(()) => true,
        Err(error) => {
            bevy::log::warn!("Can't copy to the clipboard: {error}");
            false
        }
    }
}

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "android")]
pub use android::copy_to_clipboard;
#[cfg(target_os = "android")]
pub(super) use android::{arrived, paste};

#[cfg(target_os = "ios")]
mod ios;
#[cfg(target_os = "ios")]
pub use ios::copy_to_clipboard;
#[cfg(target_os = "ios")]
pub(super) use ios::{arrived, paste};

#[cfg(target_arch = "wasm32")]
pub use browser::copy_to_clipboard;
#[cfg(target_arch = "wasm32")]
pub(super) use browser::{arrived, paste};

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    thread_local! {
        static ARRIVED: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    /// The browser's clipboard, which it only has on `https` pages and on
    /// `localhost` (so `web_sys`'s own way to it can't be trusted).
    fn clipboard() -> Option<web_sys::Clipboard> {
        let navigator = web_sys::window()?.navigator();
        let clipboard = js_sys::Reflect::get(&navigator, &JsValue::from_str("clipboard")).ok()?;
        let there = !clipboard.is_undefined() && !clipboard.is_null();
        there.then(|| clipboard.unchecked_into())
    }

    pub fn paste() -> Option<String> {
        let clipboard = clipboard()?;
        let take = Closure::once(move |text: JsValue| {
            if let Some(text) = text.as_string() {
                ARRIVED.with(|arrived| *arrived.borrow_mut() = Some(text));
            }
        });
        let refused = Closure::once(move |error: JsValue| {
            bevy::log::debug!("Nothing to paste: {error:?}");
        });
        let _ = clipboard.read_text().then2(&take, &refused);
        // (They last until the browser answers.)
        take.forget();
        refused.forget();
        None
    }

    pub fn arrived() -> Option<String> {
        ARRIVED.with(|arrived| arrived.borrow_mut().take())
    }

    pub fn copy_to_clipboard(text: &str) -> bool {
        clipboard().is_some_and(|clipboard| {
            let _ = clipboard.write_text(text);
            true
        })
    }
}
