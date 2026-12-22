//! JS bindings for `sound-logic.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;

/// `getMusicStep`.
fn get_music_step_inner(step_idx: f64) -> Result<Vec<f64>, String> {
    let out = port::get_music_step(step_idx)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "getMusicStep")]
pub fn get_music_step(step_idx: f64) -> Result<Vec<f64>, JsError> {
    crate::get_music_step_inner(step_idx).map_err(|e| JsError::new(&e))
}

/// `getBreakerSynth`.
fn get_breaker_synth_inner(index: f64, on: bool) -> Result<Vec<f64>, String> {
    let out = port::get_breaker_synth(index, on)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "getBreakerSynth")]
pub fn get_breaker_synth(index: f64, on: bool) -> Result<Vec<f64>, JsError> {
    crate::get_breaker_synth_inner(index, on).map_err(|e| JsError::new(&e))
}

/// `getClickScaleFreq`.
fn get_click_scale_freq_inner(click_idx: f64) -> Result<f64, String> {
    let out = port::get_click_scale_freq(click_idx)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "getClickScaleFreq")]
pub fn get_click_scale_freq(click_idx: f64) -> Result<f64, JsError> {
    crate::get_click_scale_freq_inner(click_idx).map_err(|e| JsError::new(&e))
}

/// `getSectionBellFreq`.
fn get_section_bell_freq_inner(section_idx: f64) -> Result<f64, String> {
    let out = port::get_section_bell_freq(section_idx)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "getSectionBellFreq")]
pub fn get_section_bell_freq(section_idx: f64) -> Result<f64, JsError> {
    crate::get_section_bell_freq_inner(section_idx).map_err(|e| JsError::new(&e))
}

/// `generateWhiteNoiseChunk`.
fn generate_white_noise_chunk_inner(
    offset: f64,
    count: f64,
    seed: f64,
) -> Result<Vec<f64>, String> {
    let out = port::generate_white_noise_chunk(offset, count, seed)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "generateWhiteNoiseChunk")]
pub fn generate_white_noise_chunk(offset: f64, count: f64, seed: f64) -> Result<Vec<f64>, JsError> {
    crate::generate_white_noise_chunk_inner(offset, count, seed).map_err(|e| JsError::new(&e))
}

/// `generateBrownNoiseChunk`.
fn generate_brown_noise_chunk_inner(
    offset: f64,
    count: f64,
    seed: f64,
    init_last: f64,
) -> Result<Vec<f64>, String> {
    let out = port::generate_brown_noise_chunk(offset, count, seed, init_last)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "generateBrownNoiseChunk")]
pub fn generate_brown_noise_chunk(
    offset: f64,
    count: f64,
    seed: f64,
    init_last: f64,
) -> Result<Vec<f64>, JsError> {
    crate::generate_brown_noise_chunk_inner(offset, count, seed, init_last)
        .map_err(|e| JsError::new(&e))
}

/// `computeEqBars`.
fn compute_eq_bars_inner(
    avg_byte: f64,
    bin2: f64,
    bin4: f64,
    bin7: f64,
    bin11: f64,
    prev_smooth: f64,
) -> Result<Vec<f64>, String> {
    let out = port::compute_eq_bars(avg_byte, bin2, bin4, bin7, bin11, prev_smooth)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeEqBars")]
pub fn compute_eq_bars(
    avg_byte: f64,
    bin2: f64,
    bin4: f64,
    bin7: f64,
    bin11: f64,
    prev_smooth: f64,
) -> Result<Vec<f64>, JsError> {
    crate::compute_eq_bars_inner(avg_byte, bin2, bin4, bin7, bin11, prev_smooth)
        .map_err(|e| JsError::new(&e))
}

/// `getDroneFreq`.
fn get_drone_freq_inner(idx: f64) -> Result<f64, String> {
    let out = port::get_drone_freq(idx)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "getDroneFreq")]
pub fn get_drone_freq(idx: f64) -> Result<f64, JsError> {
    crate::get_drone_freq_inner(idx).map_err(|e| JsError::new(&e))
}
