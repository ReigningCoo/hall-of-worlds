//! Building the app in steps, then running it. Natively the steps simply run
//! one after another. On the web they run in a task of the page's own that
//! hands the browser back its thread between steps, so the page can draw its
//! loading bar ("Starting...") and stay responsive while `main`'s second or
//! so of plugin building goes on; `App::run` follows the last step (Bevy's
//! winit runner on the web only starts the event loop and returns).

use bevy::prelude::*;

/// One step of building the app: adds some plugins, then marks
/// `performance` with its name (`mark_page`).
pub struct Step {
    mark: &'static str,
    add: Box<dyn FnOnce(&mut App)>,
}

impl Step {
    pub fn new(mark: &'static str, add: impl FnOnce(&mut App) + 'static) -> Self {
        Self {
            mark,
            add: Box::new(add),
        }
    }

    fn run(self, app: &mut App) {
        (self.add)(app);
        super::mark_page(self.mark);
    }
}

/// Runs `steps` on `app` in order, then runs the app.
#[cfg(not(target_arch = "wasm32"))]
pub fn build_in_steps(mut app: App, steps: Vec<Step>) {
    for step in steps {
        step.run(&mut app);
    }
    app.run();
}

/// Runs `steps` on `app` in order, giving the browser its thread back
/// between them, then runs the app. `main` returns before the first step.
#[cfg(target_arch = "wasm32")]
pub fn build_in_steps(mut app: App, steps: Vec<Step>) {
    wasm_bindgen_futures::spawn_local(async move {
        for step in steps {
            step.run(&mut app);
            yield_to_browser().await;
        }
        app.run();
    });
}

/// Waits for a `setTimeout(0)`: the browser draws and handles what is waiting
/// before it comes back. (Not `requestAnimationFrame`, which hardly runs in
/// a page out of sight.)
#[cfg(target_arch = "wasm32")]
async fn yield_to_browser() {
    let promise = js_sys::Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback(&resolve);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}
