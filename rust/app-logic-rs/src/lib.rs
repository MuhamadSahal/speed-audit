//! JS bindings for `app-logic.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;
pub mod utf16;

/// `formatPatchDiff`.
fn format_patch_diff_inner(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, String> {
    let out = port::format_patch_diff(sw1, sw2, sw3, sw4)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatPatchDiff")]
pub fn format_patch_diff(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, JsError> {
    crate::format_patch_diff_inner(sw1, sw2, sw3, sw4).map_err(|e| JsError::new(&e))
}

/// `formatPatchTitle`.
fn format_patch_title_inner(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, String> {
    let out = port::format_patch_title(sw1, sw2, sw3, sw4)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatPatchTitle")]
pub fn format_patch_title(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, JsError> {
    crate::format_patch_title_inner(sw1, sw2, sw3, sw4).map_err(|e| JsError::new(&e))
}

/// `formatTabTitle`.
fn format_tab_title_inner(total_ms: f64, is_hidden: bool) -> Result<String, String> {
    let out = port::format_tab_title(total_ms, is_hidden)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatTabTitle")]
pub fn format_tab_title(total_ms: f64, is_hidden: bool) -> Result<String, JsError> {
    crate::format_tab_title_inner(total_ms, is_hidden).map_err(|e| JsError::new(&e))
}

/// `computeScrollPct`.
fn compute_scroll_pct_inner(
    scroll_y: f64,
    scroll_height: f64,
    inner_height: f64,
) -> Result<f64, String> {
    let out = port::compute_scroll_pct(scroll_y, scroll_height, inner_height)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeScrollPct")]
pub fn compute_scroll_pct(
    scroll_y: f64,
    scroll_height: f64,
    inner_height: f64,
) -> Result<f64, JsError> {
    crate::compute_scroll_pct_inner(scroll_y, scroll_height, inner_height)
        .map_err(|e| JsError::new(&e))
}

/// `computeTilt`.
fn compute_tilt_inner(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_rot_x: f64,
    max_rot_y: f64,
) -> Result<Vec<f64>, String> {
    let out = port::compute_tilt(
        client_x, client_y, left, top, width, height, max_rot_x, max_rot_y,
    )?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeTilt")]
pub fn compute_tilt(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_rot_x: f64,
    max_rot_y: f64,
) -> Result<Vec<f64>, JsError> {
    crate::compute_tilt_inner(
        client_x, client_y, left, top, width, height, max_rot_x, max_rot_y,
    )
    .map_err(|e| JsError::new(&e))
}

/// `computeMagnetic`.
fn compute_magnetic_inner(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_x: f64,
    max_y: f64,
) -> Result<Vec<f64>, String> {
    let out = port::compute_magnetic(client_x, client_y, left, top, width, height, max_x, max_y)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeMagnetic")]
pub fn compute_magnetic(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_x: f64,
    max_y: f64,
) -> Result<Vec<f64>, JsError> {
    crate::compute_magnetic_inner(client_x, client_y, left, top, width, height, max_x, max_y)
        .map_err(|e| JsError::new(&e))
}

/// `stepReticleLerp`.
fn step_reticle_lerp_inner(
    cur_x: f64,
    cur_y: f64,
    target_x: f64,
    target_y: f64,
    factor: f64,
) -> Result<Vec<f64>, String> {
    let out = port::step_reticle_lerp(cur_x, cur_y, target_x, target_y, factor)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepReticleLerp")]
pub fn step_reticle_lerp(
    cur_x: f64,
    cur_y: f64,
    target_x: f64,
    target_y: f64,
    factor: f64,
) -> Result<Vec<f64>, JsError> {
    crate::step_reticle_lerp_inner(cur_x, cur_y, target_x, target_y, factor)
        .map_err(|e| JsError::new(&e))
}

/// `formatSelfAudit`.
fn format_self_audit_inner(
    hostname: String,
    ttfb: f64,
    dom_ready: f64,
    transfer_kb: String,
    dom_nodes: f64,
    script_count: f64,
    tracker_count: f64,
    sw_active: bool,
) -> Result<String, String> {
    let out = port::format_self_audit(
        hostname,
        ttfb,
        dom_ready,
        transfer_kb,
        dom_nodes,
        script_count,
        tracker_count,
        sw_active,
    )?;
    Ok(out)
}

#[wasm_bindgen(js_name = "formatSelfAudit")]
pub fn format_self_audit(
    hostname: String,
    ttfb: f64,
    dom_ready: f64,
    transfer_kb: String,
    dom_nodes: f64,
    script_count: f64,
    tracker_count: f64,
    sw_active: bool,
) -> Result<String, JsError> {
    crate::format_self_audit_inner(
        hostname,
        ttfb,
        dom_ready,
        transfer_kb,
        dom_nodes,
        script_count,
        tracker_count,
        sw_active,
    )
    .map_err(|e| JsError::new(&e))
}
