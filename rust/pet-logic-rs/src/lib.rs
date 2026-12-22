//! JS bindings for `pet-logic.mjs`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use wasm_bindgen::prelude::*;

pub mod js;
pub mod port;

/// `clampPetX`.
fn clamp_pet_x_inner(val: f64, inner_width: f64, pet_w: f64) -> Result<f64, String> {
    let out = port::clamp_pet_x(val, inner_width, pet_w)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "clampPetX")]
pub fn clamp_pet_x(val: f64, inner_width: f64, pet_w: f64) -> Result<f64, JsError> {
    crate::clamp_pet_x_inner(val, inner_width, pet_w).map_err(|e| JsError::new(&e))
}

/// `computeFollowTarget`.
fn compute_follow_target_inner(
    cursor_x: f64,
    pet_x: f64,
    inner_width: f64,
    pet_w: f64,
) -> Result<Vec<f64>, String> {
    let out = port::compute_follow_target(cursor_x, pet_x, inner_width, pet_w)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeFollowTarget")]
pub fn compute_follow_target(
    cursor_x: f64,
    pet_x: f64,
    inner_width: f64,
    pet_w: f64,
) -> Result<Vec<f64>, JsError> {
    crate::compute_follow_target_inner(cursor_x, pet_x, inner_width, pet_w)
        .map_err(|e| JsError::new(&e))
}

/// `stepPetMove`.
fn step_pet_move_inner(x: f64, target_x: f64, ball_fetching: bool) -> Result<Vec<f64>, String> {
    let out = port::step_pet_move(x, target_x, ball_fetching)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepPetMove")]
pub fn step_pet_move(x: f64, target_x: f64, ball_fetching: bool) -> Result<Vec<f64>, JsError> {
    crate::step_pet_move_inner(x, target_x, ball_fetching).map_err(|e| JsError::new(&e))
}

/// `stepArrivalDrop`.
fn step_arrival_drop_inner(elapsed_ms: f64) -> Result<Vec<f64>, String> {
    let out = port::step_arrival_drop(elapsed_ms)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepArrivalDrop")]
pub fn step_arrival_drop(elapsed_ms: f64) -> Result<Vec<f64>, JsError> {
    crate::step_arrival_drop_inner(elapsed_ms).map_err(|e| JsError::new(&e))
}

/// `stepHopArc`.
fn step_hop_arc_inner(elapsed_ms: f64, duration_ms: f64, height: f64) -> Result<Vec<f64>, String> {
    let out = port::step_hop_arc(elapsed_ms, duration_ms, height)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepHopArc")]
pub fn step_hop_arc(elapsed_ms: f64, duration_ms: f64, height: f64) -> Result<Vec<f64>, JsError> {
    crate::step_hop_arc_inner(elapsed_ms, duration_ms, height).map_err(|e| JsError::new(&e))
}

/// `computeShadow`.
fn compute_shadow_inner(total_lift: f64) -> Result<Vec<f64>, String> {
    let out = port::compute_shadow(total_lift)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeShadow")]
pub fn compute_shadow(total_lift: f64) -> Result<Vec<f64>, JsError> {
    crate::compute_shadow_inner(total_lift).map_err(|e| JsError::new(&e))
}

/// `stepBallProjectile`.
fn step_ball_projectile_inner(
    ball_x: f64,
    ball_y: f64,
    vx: f64,
    vy: f64,
    bounces: f64,
    inner_width: f64,
    gravity: f64,
) -> Result<Vec<f64>, String> {
    let out = port::step_ball_projectile(ball_x, ball_y, vx, vy, bounces, inner_width, gravity)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "stepBallProjectile")]
pub fn step_ball_projectile(
    ball_x: f64,
    ball_y: f64,
    vx: f64,
    vy: f64,
    bounces: f64,
    inner_width: f64,
    gravity: f64,
) -> Result<Vec<f64>, JsError> {
    crate::step_ball_projectile_inner(ball_x, ball_y, vx, vy, bounces, inner_width, gravity)
        .map_err(|e| JsError::new(&e))
}

/// `computeHeldPose`.
fn compute_held_pose_inner(
    client_y: f64,
    inner_height: f64,
    pet_w: f64,
    prev_drag_vx: f64,
    dx: f64,
) -> Result<Vec<f64>, String> {
    let out = port::compute_held_pose(client_y, inner_height, pet_w, prev_drag_vx, dx)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "computeHeldPose")]
pub fn compute_held_pose(
    client_y: f64,
    inner_height: f64,
    pet_w: f64,
    prev_drag_vx: f64,
    dx: f64,
) -> Result<Vec<f64>, JsError> {
    crate::compute_held_pose_inner(client_y, inner_height, pet_w, prev_drag_vx, dx)
        .map_err(|e| JsError::new(&e))
}

/// `pickPetLine`.
fn pick_pet_line_inner(category: f64, index: f64) -> Result<String, String> {
    let out = port::pick_pet_line(category, index)?;
    Ok(out)
}

#[wasm_bindgen(js_name = "pickPetLine")]
pub fn pick_pet_line(category: f64, index: f64) -> Result<String, JsError> {
    crate::pick_pet_line_inner(category, index).map_err(|e| JsError::new(&e))
}
