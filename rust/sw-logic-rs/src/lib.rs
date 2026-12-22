//! JS bindings for `sw-logic.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;

/// `classifySwRequest`.
fn classify_sw_request_inner(
    method: String,
    req_origin: String,
    self_origin: String,
    mode: String,
    pathname: String,
) -> Result<f64, String> {
    let out = port::classify_sw_request(method, req_origin, self_origin, mode, pathname)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "classifySwRequest")]
pub fn classify_sw_request(
    method: String,
    req_origin: String,
    self_origin: String,
    mode: String,
    pathname: String,
) -> Result<f64, JsError> {
    crate::classify_sw_request_inner(method, req_origin, self_origin, mode, pathname)
        .map_err(|e| JsError::new(&e))
}

/// `shouldDeleteCache`.
fn should_delete_cache_inner(cache_key: String, active_cache: String) -> Result<bool, String> {
    let out = port::should_delete_cache(cache_key, active_cache)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "shouldDeleteCache")]
pub fn should_delete_cache(cache_key: String, active_cache: String) -> Result<bool, JsError> {
    crate::should_delete_cache_inner(cache_key, active_cache).map_err(|e| JsError::new(&e))
}
