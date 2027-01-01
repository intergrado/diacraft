//! The page's listener for the state of Scroll Lock. It exists on `wasm32` only, and is one of the places that touch the DOM.

use wasm_bindgen::{JsCast as _, JsValue};
use web_sys::KeyboardEvent;

use super::LastKey;
use crate::page::web::listen;

/// The lock's name in a key's event (UI Events, "Modifier keys").
const LOCK: &str = "ScrollLock";

/// The page's Scroll Lock for the window, read from now on with each key that it changes.
pub(crate) fn install() -> LastKey {
    let lock = LastKey::default();
    if let Some(window) = web_sys::window().map(JsValue::from) {
        let heard = lock.clone();
        // In the capture phase of the window, so before eframe's listener on the canvas, which hands the key to the window. It stops nothing.
        listen(&window, "keydown", true, move |event| {
            if let Some(event) = event.dyn_ref::<KeyboardEvent>() {
                heard.key_down(&event.key(), || event.get_modifier_state(LOCK));
            }
        });
    }
    lock
}
