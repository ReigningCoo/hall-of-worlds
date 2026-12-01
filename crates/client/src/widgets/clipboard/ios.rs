//! iOS's clipboard: the general `UIPasteboard`, plain text only. Pasting
//! another app's text may show iOS's own "Allow Paste" question first.

use objc2_foundation::NSString;
use objc2_ui_kit::UIPasteboard;

/// What the clipboard holds as text, if anything, straight away.
pub fn paste() -> Option<String> {
    // SAFETY: the system's pasteboard, read as text.
    let text = unsafe { UIPasteboard::generalPasteboard().string() };
    if text.is_none() {
        bevy::log::debug!("Nothing to paste: no text on the clipboard");
    }
    text.map(|text| text.to_string())
}

/// Text asked for by `paste` that has come since: only ever in a browser.
pub fn arrived() -> Option<String> {
    None
}

/// Puts this text on the clipboard.
pub fn copy_to_clipboard(text: &str) -> bool {
    // SAFETY: the system's pasteboard, given plain text.
    unsafe { UIPasteboard::generalPasteboard().setString(Some(&NSString::from_str(text))) };
    true
}
