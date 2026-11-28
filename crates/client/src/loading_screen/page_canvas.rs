//! Web only: the page's `<canvas id="game">` lent to Bevy's renderer before
//! the window exists. `RenderPlugin` asks for a graphics adapter from a task
//! of the page's own, using the primary window's handle as it is when the
//! task first runs; WebGL has no adapter without a canvas. Built in one go,
//! that task only ran after `App::run` had made the window. Built in steps,
//! it runs at the first step's break, before then: so the primary window's
//! handle is filled in first with a handle to the same canvas (the way wgpu
//! finds one, by `data-raw-handle`), which winit replaces with its own as it
//! makes the window. The adapter, device and the window's own surface then
//! all share the canvas's one WebGL context, as before.

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, RawHandleWrapper, RawHandleWrapperHolder, WindowWrapper};
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, RawDisplayHandle,
    RawWindowHandle, WebDisplayHandle, WebWindowHandle, WindowHandle,
};

/// `data-raw-handle` given to the canvas until winit numbers it itself.
const HANDLE_ID: u32 = 1;

/// The page's canvas, by its `data-raw-handle`.
struct PageCanvas;

impl HasWindowHandle for PageCanvas {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        let raw = RawWindowHandle::Web(WebWindowHandle::new(HANDLE_ID));
        // SAFETY: a web handle is only a number, looked up in the page.
        Ok(unsafe { WindowHandle::borrow_raw(raw) })
    }
}

impl HasDisplayHandle for PageCanvas {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        let raw = RawDisplayHandle::Web(WebDisplayHandle::new());
        // SAFETY: as above; the web's display handle holds nothing.
        Ok(unsafe { DisplayHandle::borrow_raw(raw) })
    }
}

/// Fills in the primary window's handle with the page's canvas, if the
/// window has none yet. Added after `WindowPlugin`, before `RenderPlugin`.
pub fn lend_canvas(app: &mut App) {
    let canvas = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("game"));
    let Some(canvas) = canvas else {
        return;
    };
    let _ = canvas.set_attribute("data-raw-handle", &HANDLE_ID.to_string());
    let world = app.world_mut();
    let mut windows = world.query_filtered::<&RawHandleWrapperHolder, With<PrimaryWindow>>();
    let Ok(holder) = windows.single(world) else {
        return;
    };
    let Ok(wrapper) = RawHandleWrapper::new(&WindowWrapper::new(PageCanvas)) else {
        return;
    };
    let mut handle = holder.0.lock().unwrap();
    if handle.is_none() {
        *handle = Some(wrapper);
    }
}
