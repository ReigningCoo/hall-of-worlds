//! iOS's own way to log in on a web page: a browser sheet over the game
//! (`ASWebAuthenticationSession`), which closes by itself when the page goes
//! to the app's address and hands that address to this app alone. The game
//! stays open behind it, where Safari would have it put to sleep.
//!
//! The class is declared here, as the crate of bindings for its framework also
//! needs macOS's AppKit.

use std::cell::RefCell;

use block2::{Block, RcBlock};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{NSObject, NSObjectProtocol};
use objc2::{
    ClassType, DeclaredClass, declare_class, extern_class, extern_methods, msg_send_id, mutability,
};
use objc2_foundation::{MainThreadMarker, NSError, NSString, NSURL};
use objc2_ui_kit::{UIApplication, UIWindow};
use shared::protocol::APP_SCHEME;

use crate::common::browser::app_address::app_opened_at;

/// The player closed the sheet (`ASWebAuthenticationSessionErrorCodeCanceledLogin`).
const CLOSED: isize = 1;

/// What is told how it went: the address, or an error.
type Finished = Block<dyn Fn(*mut NSURL, *mut NSError)>;

#[link(name = "AuthenticationServices", kind = "framework")]
unsafe extern "C" {}

extern_class!(
    struct ASWebAuthenticationSession;

    unsafe impl ClassType for ASWebAuthenticationSession {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
    }
);

extern_methods!(
    unsafe impl ASWebAuthenticationSession {
        #[method_id(@__retain_semantics Init initWithURL:callbackURLScheme:completionHandler:)]
        unsafe fn init(
            this: Allocated<Self>,
            url: &NSURL,
            scheme: &NSString,
            finished: &Finished,
        ) -> Retained<Self>;

        /// Keeps only a weak reference to it.
        #[method(setPresentationContextProvider:)]
        unsafe fn set_provider(&self, provider: &Provider);

        #[method(start)]
        unsafe fn start(&self) -> bool;

        #[method(cancel)]
        unsafe fn cancel(&self);
    }
);

declare_class!(
    /// Says which window the sheet opens over
    /// (`ASWebAuthenticationPresentationContextProviding`).
    struct Provider;

    unsafe impl ClassType for Provider {
        type Super = NSObject;
        type Mutability = mutability::MainThreadOnly;
        const NAME: &'static str = "HallOfWorldsLoginProvider";
    }

    impl DeclaredClass for Provider {
        type Ivars = Retained<UIWindow>;
    }

    unsafe impl NSObjectProtocol for Provider {}

    unsafe impl Provider {
        #[method_id(presentationAnchorForWebAuthenticationSession:)]
        fn window(&self, _session: &ASWebAuthenticationSession) -> Retained<UIWindow> {
            self.ivars().clone()
        }
    }
);

/// The sheet last shown, kept until the next as nothing else keeps it.
struct Shown {
    session: Retained<ASWebAuthenticationSession>,
    _provider: Retained<Provider>,
}

thread_local! {
    /// Only ever used on the main thread.
    static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
}

/// Opens the sheet at `url`, in place of any other. An error says why not,
/// without the address.
pub(super) fn show(app: &UIApplication, url: &str) -> Result<(), String> {
    let main_thread = MainThreadMarker::from(app);
    let window = window(app).ok_or("the game has no window")?;
    // SAFETY: a plain string, read as an address (`None` if it isn't one).
    let address = unsafe { NSURL::URLWithString(&NSString::from_str(url)) }
        .ok_or("not an address iOS accepts")?;
    let provider = main_thread.alloc::<Provider>().set_ivars(window);
    // SAFETY: `NSObject`'s own `init`.
    let provider: Retained<Provider> = unsafe { msg_send_id![super(provider), init] };
    let finished = RcBlock::new(finished);
    let scheme = NSString::from_str(APP_SCHEME);
    // SAFETY: on the main thread, with the types iOS documents; the session
    // copies the block, and `Shown` keeps the provider as long as the session.
    let session = unsafe {
        let session = main_thread.alloc::<ASWebAuthenticationSession>();
        let session = ASWebAuthenticationSession::init(session, &address, &scheme, &finished);
        session.set_provider(&provider);
        session
    };
    let shown = Shown {
        session: session.clone(),
        _provider: provider,
    };
    // Taken out before it is closed, which may tell `finished` at once.
    if let Some(last) = SHOWN.replace(Some(shown)) {
        // SAFETY: on the main thread; nothing happens if it is over.
        unsafe { last.session.cancel() };
    }
    // SAFETY: on the main thread, with its provider set.
    match unsafe { session.start() } {
        true => Ok(()),
        false => Err("iOS didn't open it".into()),
    }
}

/// The game's window: the one taking keys, else any.
fn window(app: &UIApplication) -> Option<Retained<UIWindow>> {
    // The game has one scene, so the ways that don't ask for one still do.
    // SAFETY: on the main thread, which having `app` says.
    #[allow(deprecated)]
    let key = unsafe { app.keyWindow() };
    #[allow(deprecated)]
    key.or_else(|| app.windows().first_retained())
}

/// The sheet has closed, on the main thread: with the address the page went
/// to, or an error (one of the two is null).
fn finished(address: *mut NSURL, error: *mut NSError) {
    // SAFETY: null or an address that lasts for this call.
    let address = unsafe { address.as_ref() };
    // SAFETY: as above.
    if let Some(address) = address.and_then(|address| unsafe { address.absoluteString() }) {
        app_opened_at(address.to_string());
        return;
    }
    // SAFETY: null or an error that lasts for this call.
    match unsafe { error.as_ref() } {
        // The game's own screen offers Open Again and Back.
        Some(error) if error.code() == CLOSED => {}
        Some(error) => bevy::log::warn!("The login page closed: {}", error.localizedDescription()),
        None => bevy::log::warn!("The login page closed without saying why"),
    }
}
