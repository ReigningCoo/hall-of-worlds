//! On desktops: a listener on this computer alone (`127.0.0.1`, a port the
//! system picks) that the server sends the browser on to with the receipt. It
//! is open only while a login is under way: until the receipt has come, the
//! login is given up on (dropping `Way`), or `OPEN_FOR` has passed. It takes
//! nothing but the login's own receipt.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, TcpListener};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use shared::protocol::{ComeBack, LoginReceipt};

mod request;

/// A little longer than a server gives for logging in and finishing.
const OPEN_FOR: Duration = Duration::from_secs(12 * 60);

/// How often it looks for the browser.
const LOOK_EVERY: Duration = Duration::from_millis(50);

/// What the game and the listening thread share.
#[derive(Default)]
struct Shared {
    /// The login's state, once the server has given it.
    state: Mutex<Option<String>>,
    /// Nobody is waiting any more.
    over: AtomicBool,
}

pub(super) struct Way {
    shared: Arc<Shared>,
    /// In a mutex only so that Bevy may share the resource between threads.
    receipts: Mutex<Receiver<LoginReceipt>>,
}

impl Way {
    pub(super) fn open() -> Result<(Self, ComeBack), String> {
        let problem = |error| format!("the game can't listen for the browser: {error}");
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).map_err(problem)?;
        listener.set_nonblocking(true).map_err(problem)?;
        let port = listener.local_addr().map_err(problem)?.port();
        let shared = Arc::<Shared>::default();
        let (sender, receipts) = channel();
        let listening = shared.clone();
        thread::Builder::new()
            .name("login listener".into())
            .spawn(move || listen(&listener, &listening, &sender))
            .map_err(problem)?;
        let receipts = Mutex::new(receipts);
        Ok((Self { shared, receipts }, ComeBack::Loopback { port }))
    }

    pub(super) fn expect(&mut self, state: &str) {
        *self.shared.state.lock().expect("never poisoned") = Some(state.to_owned());
    }

    pub(super) fn receipt(&self) -> Option<LoginReceipt> {
        let receipts = self.receipts.lock().expect("never poisoned");
        receipts.try_recv().ok()
    }
}

impl Drop for Way {
    fn drop(&mut self) {
        self.shared.over.store(true, Ordering::Relaxed);
    }
}

/// Answers whoever connects, one at a time, until the receipt has come or
/// nobody waits for it.
fn listen(listener: &TcpListener, shared: &Shared, receipts: &Sender<LoginReceipt>) {
    let until = Instant::now() + OPEN_FOR;
    while !shared.over.load(Ordering::Relaxed) && Instant::now() < until {
        match listener.accept() {
            Ok((stream, _)) => {
                let state = shared.state.lock().expect("never poisoned").clone();
                if let Some(receipt) = request::answer(stream, state.as_deref()) {
                    let _ = receipts.send(receipt);
                    return;
                }
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => thread::sleep(LOOK_EVERY),
            // One connection that failed, not the listener.
            Err(_) => thread::sleep(LOOK_EVERY),
        }
    }
}

#[cfg(test)]
mod tests;
