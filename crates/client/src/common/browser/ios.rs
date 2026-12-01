//! iOS: `UIApplication`'s `openURL`, which opens the page in Safari (or the
//! player's chosen browser). UIKit is only for the main thread, so a page
//! asked for waits there until `open_waiting_pages` (run by `phone` on the
//! main thread) opens it, at most a frame later.

use std::sync::Mutex;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{MainThreadMarker, NSDictionary, NSString, NSURL};
use objc2_ui_kit::{UIApplication, UIApplicationOpenExternalURLOptionsKey};

/// Pages asked for, not opened yet.
static WAITING: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub(super) fn open(url: &str) -> Result<(), String> {
    WAITING.lock().expect("never poisoned").push(url.to_owned());
    Ok(())
}

/// Opens the pages asked for since last time. Only on the main thread: the
/// marker says it is.
pub fn open_waiting_pages(main_thread: MainThreadMarker) {
    let waiting = std::mem::take(&mut *WAITING.lock().expect("never poisoned"));
    if waiting.is_empty() {
        return;
    }
    let app = UIApplication::sharedApplication(main_thread);
    for url in waiting {
        // SAFETY: a plain string, read as an address (`None` if it isn't one).
        let Some(address) = (unsafe { NSURL::URLWithString(&NSString::from_str(&url)) }) else {
            bevy::log::warn!("Can't open {url}: not an address iOS accepts");
            continue;
        };
        let options: Retained<NSDictionary<UIApplicationOpenExternalURLOptionsKey, AnyObject>> =
            NSDictionary::new();
        // SAFETY: an address and no options, with nothing to call back.
        unsafe { app.openURL_options_completionHandler(&address, &options, None) };
    }
}
