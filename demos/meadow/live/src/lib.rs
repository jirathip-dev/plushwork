mod colours;
mod demo;
mod flock;
mod glow;
mod ground;
mod quilt;
mod show;
mod sound;
mod talk;
mod thread;
mod turned;

use wasm_bindgen::prelude::wasm_bindgen;

/// Draws the meadow on the page's canvas with this id. `trouble` says why, if it cannot.
#[wasm_bindgen]
pub fn start(canvas: &str) {
    stage::start::open(canvas, demo::Demo::new);
}

/// The numbers of the sounds that started since the last time this was asked.
#[wasm_bindgen]
#[must_use]
pub fn rang() -> Vec<u32> {
    talk::rang()
}

/// One sound as samples at this rate, or nothing for a number that has none.
#[wasm_bindgen]
#[must_use]
pub fn sound(number: u32, rate: f32) -> Vec<f32> {
    sound::made(number, rate)
}

/// How much of the thread is wound, 0 to 1, how many plushies follow, the way to the spool from the view's middle, in radians to the right, and how far off the view's edge is.
#[wasm_bindgen]
#[must_use]
pub fn gone() -> Vec<f32> {
    talk::far()
}
