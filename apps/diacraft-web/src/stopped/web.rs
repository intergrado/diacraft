//! The panic hook that leaves a panic's words on the page, for the card of a stopped program. It exists on `wasm32` only, and touches the DOM.
//!
//! Nothing here may panic (a panic inside a panic hook ends the program at once, and the words are lost): every browser call that can fail is matched, and a failure is let go.

use wasm_bindgen::JsValue;

/// The property of `window` that the page's script reads the words from.
const STOPPED_PROPERTY: &str = "diacraftStopped";

/// Sets the hook. Call it before `eframe::WebRunner::new()`, which keeps the hook it finds, logs the panic itself and calls it.
pub(crate) fn install() {
    std::panic::set_hook(Box::new(|info| {
        let Some(window) = web_sys::window() else { return };
        // A page that will not take the words shows its card without them, and the console has the panic.
        let _ = js_sys::Reflect::set(&window, &JsValue::from_str(STOPPED_PROPERTY), &JsValue::from_str(&super::line(info)));
    }));
}
