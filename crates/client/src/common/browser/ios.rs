//! iOS: `UIApplication`'s `openURL`, which opens the page in Safari (or the
//! player's chosen browser); a page to log in on opens over the game instead
//! (`login_sheet`). UIKit is only for the main thread, so a page asked for
//! waits there until `open_waiting_pages` (run by `phone` on the main thread)
//! opens it, at most a frame later.

use std::sync::Mutex;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{MainThreadMarker, NSDictionary, NSString, NSURL};
use objc2_ui_kit::{UIApplication, UIApplicationOpenExternalURLOptionsKey};

mod login_sheet;

/// A page asked for.
enum Page {
    /// For the player's browser.
    Browser(String),
    /// To log in on, coming back to the game.
    Login(String),
}

/// Pages asked for, not opened yet.
static WAITING: Mutex<Vec<Page>> = Mutex::new(Vec::new());

pub(super) fn open(url: &str) -> Result<(), String> {
    ask(Page::Browser(url.to_owned()));
    Ok(())
}

pub(super) fn open_login(url: &str) {
    ask(Page::Login(url.to_owned()));
}

fn ask(page: Page) {
    WAITING.lock().expect("never poisoned").push(page);
}

/// Opens the pages asked for since last time. Only on the main thread: the
/// marker says it is.
pub fn open_waiting_pages(main_thread: MainThreadMarker) {
    let waiting = std::mem::take(&mut *WAITING.lock().expect("never poisoned"));
    if waiting.is_empty() {
        return;
    }
    let app = UIApplication::sharedApplication(main_thread);
    for page in waiting {
        let url = match page {
            Page::Browser(url) => url,
            Page::Login(url) => {
                if let Err(reason) = login_sheet::show(&app, &url) {
                    bevy::log::warn!("Can't open the login page: {reason}");
                }
                continue;
            }
        };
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
