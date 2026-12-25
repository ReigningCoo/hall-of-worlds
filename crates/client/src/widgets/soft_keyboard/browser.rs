//! The browser's side: a hidden HTML `textarea` taking the typing.

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{HtmlElement, HtmlTextAreaElement, KeyboardEvent, PointerEvent};

use super::give_back::GiveBack;
use super::{Key, Rect, chars_before, utf16};

struct Hidden {
    input: HtmlTextAreaElement,
    /// The game's own canvas, whose keys the game hears.
    canvas: HtmlElement,
    give_back: RefCell<GiveBack>,
    places: Rc<RefCell<Vec<Rect>>>,
    keys: Rc<RefCell<Vec<Key>>>,
}

thread_local! {
    static HIDDEN: Option<Hidden> = make_hidden();
}

fn make_hidden() -> Option<Hidden> {
    let document = web_sys::window()?.document()?;
    let canvas: HtmlElement = document.query_selector("#game").ok()??.dyn_into().ok()?;
    let input: HtmlTextAreaElement = document.create_element("textarea").ok()?.dyn_into().ok()?;
    let style = input.style();
    // Under 16 px, iPads zoom the page to the input.
    for (name, value) in [
        ("position", "fixed"),
        ("top", "0"),
        ("left", "0"),
        ("width", "1px"),
        ("height", "1px"),
        ("opacity", "0"),
        ("font-size", "16px"),
    ] {
        style.set_property(name, value).ok()?;
    }
    input.set_attribute("autocomplete", "off").ok()?;
    input.set_attribute("autocapitalize", "off").ok()?;
    document.body()?.append_child(&input).ok()?;

    let places = Rc::new(RefCell::new(Vec::<Rect>::new()));
    let on_lift = {
        let (places, input, canvas) = (places.clone(), input.clone(), canvas.clone());
        Closure::<dyn FnMut(PointerEvent)>::new(move |event: PointerEvent| {
            let corner = canvas.get_bounding_client_rect();
            let at = bevy::math::Vec2::new(
                event.client_x() as f32 - corner.left() as f32,
                event.client_y() as f32 - corner.top() as f32,
            );
            if places.borrow().iter().any(|place| place.contains(at)) {
                let _ = input.focus();
            }
        })
    };
    canvas
        .add_event_listener_with_callback("pointerup", on_lift.as_ref().unchecked_ref())
        .ok()?;
    // (It lasts as long as the page.)
    on_lift.forget();

    let keys = Rc::new(RefCell::new(Vec::new()));
    let on_key = {
        let keys = keys.clone();
        Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
            match event.key().as_str() {
                "Enter" => keys.borrow_mut().push(Key::Return),
                "Escape" => keys.borrow_mut().push(Key::Escape),
                _ => {}
            }
        })
    };
    input
        .add_event_listener_with_callback("keydown", on_key.as_ref().unchecked_ref())
        .ok()?;
    on_key.forget();

    Some(Hidden {
        input,
        canvas,
        give_back: RefCell::default(),
        places,
        keys,
    })
}

/// Where text boxes are, in logical pixels; none puts the on-screen keyboard
/// away.
pub fn set_boxes(places: Vec<Rect>) {
    HIDDEN.with(|hidden| {
        if let Some(hidden) = hidden {
            if places.is_empty() && !hidden.places.borrow().is_empty() {
                let _ = hidden.input.blur();
            }
            *hidden.places.borrow_mut() = places;
        }
    });
}

/// What the box says, with its selection from `anchor` to `caret` (in
/// characters), so typing there goes where the caret is.
pub fn show_text(text: &str, anchor: usize, caret: usize) {
    HIDDEN.with(|hidden| {
        if let Some(hidden) = hidden {
            hidden.input.set_value(text);
            let (from, to) = (
                utf16(text, anchor.min(caret)),
                utf16(text, anchor.max(caret)),
            );
            let way = if caret < anchor {
                "backward"
            } else {
                "forward"
            };
            let _ = hidden
                .input
                .set_selection_range_with_direction(from, to, way);
        }
    });
}

/// What has been typed there, if it differs from `current`, and where the
/// caret is now, in characters.
pub fn typed(current: &str) -> Option<(String, usize)> {
    HIDDEN.with(|hidden| {
        let input = &hidden.as_ref()?.input;
        let value = input.value();
        if value == current {
            return None;
        }
        let units = input.selection_end().ok().flatten().unwrap_or(u32::MAX) as usize;
        let caret = chars_before(&value, units);
        Some((value, caret))
    })
}

/// Gives the keys back to the game's canvas once no box wants them
/// (`wanted`): the input keeps them otherwise, and the game hears none. This
/// puts an on-screen keyboard away too. Called each frame.
pub fn keep_keys(wanted: bool) {
    HIDDEN.with(|hidden| {
        let Some(hidden) = hidden else {
            return;
        };
        let document = hidden.input.owner_document();
        let focused = document.and_then(|document| document.active_element());
        let focused = focused.is_some_and(|on| on.is_same_node(Some(&hidden.input)));
        if hidden.give_back.borrow_mut().now(wanted, focused) {
            let _ = hidden.input.blur();
            let _ = hidden.canvas.focus();
        }
    });
}

/// Raised by tapping a box (`set_boxes`), never asked for.
pub fn raise(_wanted: bool) {}

pub fn take_keys() -> Vec<Key> {
    HIDDEN.with(|hidden| {
        hidden.as_ref().map_or_else(Vec::new, |hidden| {
            hidden.keys.borrow_mut().drain(..).collect()
        })
    })
}
