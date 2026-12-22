//! SPEEDFIX // LAB: 100% Pure Rust/WASM browser runtime lifted from 5 rust-anything gated crates.

#![forbid(unsafe_code)]

use wasm_bindgen::prelude::*;

mod app;
mod pet;
mod sound;

/// Boot the entire SPEEDFIX // LAB web application inside WebAssembly.
#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    app::start_app()
}
