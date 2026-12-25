use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn hello() {
    if let Some(window) = web_sys::window() {
        let _ = window.alert_with_message("Καλώς ορίσατε στη σελίδα μου");
    }
}
