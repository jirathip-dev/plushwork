mod demo;
mod island;
#[cfg(test)]
mod walks;

use wasm_bindgen::prelude::wasm_bindgen;

/// Draws the table on the page's canvas with this id. `trouble` says why, if it cannot.
#[wasm_bindgen]
pub fn start(canvas: &str) {
    stage::start::open(canvas, demo::Demo::new);
}
