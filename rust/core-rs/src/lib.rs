//! JS bindings for `core.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod port;
pub mod utf16;

/// `computeLcpMetrics`.
fn compute_lcp_metrics_inner(
    sw1: bool,
    sw2: bool,
    sw3: bool,
    sw4: bool,
) -> Result<Vec<f64>, String> {
    let out = port::compute_lcp_metrics(sw1, sw2, sw3, sw4)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeLcpMetrics")]
pub fn compute_lcp_metrics(
    sw1: bool,
    sw2: bool,
    sw3: bool,
    sw4: bool,
) -> Result<Vec<f64>, JsError> {
    crate::compute_lcp_metrics_inner(sw1, sw2, sw3, sw4).map_err(|e| JsError::new(&e))
}

/// `computeOdometerMs`.
fn compute_odometer_ms_inner(
    start_ms: f64,
    target_ms: f64,
    elapsed_ms: f64,
    duration_ms: f64,
) -> Result<f64, String> {
    let out = port::compute_odometer_ms(start_ms, target_ms, elapsed_ms, duration_ms)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeOdometerMs")]
pub fn compute_odometer_ms(
    start_ms: f64,
    target_ms: f64,
    elapsed_ms: f64,
    duration_ms: f64,
) -> Result<f64, JsError> {
    crate::compute_odometer_ms_inner(start_ms, target_ms, elapsed_ms, duration_ms)
        .map_err(|e| JsError::new(&e))
}

/// `stepPetFall`.
fn step_pet_fall_inner(
    lift: f64,
    vy: f64,
    x: f64,
    vx: f64,
    min_x: f64,
    max_x: f64,
    gravity: f64,
) -> Result<Vec<f64>, String> {
    let out = port::step_pet_fall(lift, vy, x, vx, min_x, max_x, gravity)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepPetFall")]
pub fn step_pet_fall(
    lift: f64,
    vy: f64,
    x: f64,
    vx: f64,
    min_x: f64,
    max_x: f64,
    gravity: f64,
) -> Result<Vec<f64>, JsError> {
    crate::step_pet_fall_inner(lift, vy, x, vx, min_x, max_x, gravity).map_err(|e| JsError::new(&e))
}

/// `composeByteSprite`.
fn compose_byte_sprite_inner(
    eyes_mode: f64,
    mouth_mode: f64,
    tail_mode: f64,
    legs_mode: f64,
) -> Result<String, String> {
    let out = port::compose_byte_sprite(eyes_mode, mouth_mode, tail_mode, legs_mode)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "composeByteSprite")]
pub fn compose_byte_sprite(
    eyes_mode: f64,
    mouth_mode: f64,
    tail_mode: f64,
    legs_mode: f64,
) -> Result<String, JsError> {
    crate::compose_byte_sprite_inner(eyes_mode, mouth_mode, tail_mode, legs_mode)
        .map_err(|e| JsError::new(&e))
}

/// `generateReverbChunk`.
fn generate_reverb_chunk_inner(
    offset: f64,
    count: f64,
    total_len: f64,
    seed: f64,
    decay_exp: f64,
) -> Result<Vec<f64>, String> {
    let out = port::generate_reverb_chunk(offset, count, total_len, seed, decay_exp)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "generateReverbChunk")]
pub fn generate_reverb_chunk(
    offset: f64,
    count: f64,
    total_len: f64,
    seed: f64,
    decay_exp: f64,
) -> Result<Vec<f64>, JsError> {
    crate::generate_reverb_chunk_inner(offset, count, total_len, seed, decay_exp)
        .map_err(|e| JsError::new(&e))
}
