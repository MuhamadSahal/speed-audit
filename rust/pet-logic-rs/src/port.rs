//! The Rust port of `pet-logic.mjs`.
//!
//! Verified against the original JS behavior via `rust-anything record/diff/fuzz/gate`.

#![forbid(unsafe_code)]

fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

fn js_min(a: f64, b: f64) -> f64 {
    if a < b {
        a
    } else if b < a {
        b
    } else if a.is_sign_negative() {
        a
    } else {
        b
    }
}

fn js_max(a: f64, b: f64) -> f64 {
    if a > b {
        a
    } else if b > a {
        b
    } else if a.is_sign_positive() {
        a
    } else {
        b
    }
}

fn js_clamp(v: f64, lo: f64, hi: f64) -> f64 {
    js_max(lo, js_min(hi, v))
}

/// Port of `clampPetX` (`pet-logic.mjs:10`).
pub fn clamp_pet_x(val: f64, inner_width: f64, pet_w: f64) -> Result<f64, String> {
    let v = finite_or_zero(val);
    let iw = finite_or_zero(inner_width);
    let pw = finite_or_zero(pet_w);
    let hi = iw - pw - 8.0;
    Ok(js_max(8.0, js_min(hi, v)))
}

/// Port of `computeFollowTarget` (`pet-logic.mjs:26`).
pub fn compute_follow_target(
    cursor_x: f64,
    pet_x: f64,
    inner_width: f64,
    pet_w: f64,
) -> Result<Vec<f64>, String> {
    let cx = finite_or_zero(cursor_x);
    let px = finite_or_zero(pet_x);
    let iw = finite_or_zero(inner_width);
    let pw = finite_or_zero(pet_w);
    let side = if cx > px + pw / 2.0 { 1.0 } else { -1.0 };
    let target = clamp_pet_x(cx - side * 64.0, iw, pw)?;
    Ok(vec![target, side])
}

/// Port of `stepPetMove` (`pet-logic.mjs:43`).
pub fn step_pet_move(x: f64, target_x: f64, ball_fetching: bool) -> Result<Vec<f64>, String> {
    let cur_x = finite_or_zero(x);
    let tx = finite_or_zero(target_x);
    let dist = tx - cur_x;
    let abs = dist.abs();
    let facing = if dist < 0.0 { 180.0 } else { 0.0 };

    if abs <= 2.0 {
        return Ok(vec![tx, facing, 1.0, 0.0]);
    }
    let running = abs > 260.0 || ball_fetching;
    let speed = if running { 5.5 } else { 2.2 };
    let step = js_min(speed, abs);
    let next_x = if dist < 0.0 {
        cur_x - step
    } else {
        cur_x + step
    };
    Ok(vec![next_x, facing, 0.0, if running { 1.0 } else { 0.0 }])
}

/// Port of `stepArrivalDrop` (`pet-logic.mjs:65`).
pub fn step_arrival_drop(elapsed_ms: f64) -> Result<Vec<f64>, String> {
    let e = finite_or_zero(elapsed_ms);
    let p = js_clamp(e / 520.0, 0.0, 1.0);
    if p >= 1.0 {
        return Ok(vec![0.0, 1.0]);
    }
    let hop = if p < 0.68 {
        let k = p / 0.68;
        (1.0 - k * k) * 120.0
    } else {
        let k = (p - 0.68) / 0.32;
        (k * std::f64::consts::PI).sin() * 16.0
    };
    Ok(vec![hop, 0.0])
}

/// Port of `stepHopArc` (`pet-logic.mjs:89`).
pub fn step_hop_arc(elapsed_ms: f64, duration_ms: f64, height: f64) -> Result<Vec<f64>, String> {
    let e = finite_or_zero(elapsed_ms);
    let d = finite_or_zero(duration_ms);
    let h = finite_or_zero(height);
    if d <= 0.0 {
        return Ok(vec![0.0, 1.0]);
    }
    let p = js_clamp(e / d, 0.0, 1.0);
    if p >= 1.0 {
        return Ok(vec![0.0, 1.0]);
    }
    Ok(vec![(p * std::f64::consts::PI).sin() * h, 0.0])
}

/// Port of `computeShadow` (`pet-logic.mjs:108`).
pub fn compute_shadow(total_lift: f64) -> Result<Vec<f64>, String> {
    let l = finite_or_zero(total_lift);
    let sx = js_clamp(1.0 - l / 420.0, 0.28, 1.0);
    let op = js_clamp(1.0 - l / 520.0, 0.18, 1.0);
    Ok(vec![sx, op])
}

/// Port of `stepBallProjectile` (`pet-logic.mjs:126`).
pub fn step_ball_projectile(
    ball_x: f64,
    ball_y: f64,
    vx: f64,
    vy: f64,
    bounces: f64,
    inner_width: f64,
    gravity: f64,
) -> Result<Vec<f64>, String> {
    let bx = finite_or_zero(ball_x);
    let by = finite_or_zero(ball_y);
    let mut nvx = finite_or_zero(vx);
    let mut nvy = finite_or_zero(vy);
    let mut nb = if bounces.is_finite() {
        bounces.trunc()
    } else {
        0.0
    };
    let iw = finite_or_zero(inner_width);
    let g = finite_or_zero(gravity);

    let max_x = js_max(10.0, iw - 24.0);
    let nx = js_clamp(bx + nvx, 10.0, max_x);
    let mut ny = by + nvy;
    nvy += g;
    let mut bounced = 0.0;
    let mut done = 0.0;

    if ny >= 0.0 {
        ny = 0.0;
        if nb < 2.0 {
            nb += 1.0;
            nvy = -nvy.abs() * 0.45;
            nvx *= 0.72;
            bounced = 1.0;
        } else {
            nvy = 0.0;
            nvx = 0.0;
            done = 1.0;
        }
    }

    Ok(vec![nx, ny, nvx, nvy, nb, bounced, done])
}

/// Port of `computeHeldPose` (`pet-logic.mjs:168`).
pub fn compute_held_pose(
    client_y: f64,
    inner_height: f64,
    pet_w: f64,
    prev_drag_vx: f64,
    dx: f64,
) -> Result<Vec<f64>, String> {
    let cy = finite_or_zero(client_y);
    let ih = finite_or_zero(inner_height);
    let pw = finite_or_zero(pet_w);
    let pvx = finite_or_zero(prev_drag_vx);
    let d = finite_or_zero(dx);

    let max_lift = js_max(28.0, ih - pw - 24.0);
    let lift = js_clamp(ih - 12.0 - pw / 2.0 - cy, 28.0, max_lift);
    let next_drag_vx = pvx * 0.55 + d * 0.45;
    let dangle = js_clamp(-next_drag_vx * 1.6, -22.0, 22.0);
    Ok(vec![lift, next_drag_vx, dangle])
}

/// Port of `pickPetLine` (`pet-logic.mjs:188`).
pub fn pick_pet_line(category: f64, index: f64) -> Result<String, String> {
    let cat = if category.is_finite() {
        category.trunc()
    } else {
        0.0
    };
    let idx_f = if index.is_finite() {
        let t = index.trunc();
        if t == 0.0 { 0.0 } else { t }
    } else {
        0.0
    };
    let idx_s = crate::js::number_to_string(idx_f);

    let s = if cat == 0.0 {
        const LINES: [&str; 6] = [
            "yip! \u{2665}",
            "again! again!",
            "*wags tail*",
            "1.80s or bust!",
            "you're my favorite human",
            "*happy zoomies*",
        ];
        LINES[idx_f.rem_euclid(6.0) as usize].to_string()
    } else if cat == 1.0 {
        const LINES: [&str; 5] = [
            "wheee!! \u{2665}",
            "up up up! \u{266a}",
            "i'm flying!!",
            "hold me forever \u{2665}",
            "*happy dangling*",
        ];
        LINES[idx_f.rem_euclid(5.0) as usize].to_string()
    } else if cat == 2.0 {
        const LINES: [&str; 3] = ["whoaaa!!", "incoming!!", "geronimo!!"];
        LINES[idx_f.rem_euclid(3.0) as usize].to_string()
    } else if cat == 3.0 {
        const LINES: [&str; 4] = [
            "oof! nailed it",
            "10/10 landing!",
            "*dusts off paws*",
            "again! drop me again!",
        ];
        LINES[idx_f.rem_euclid(4.0) as usize].to_string()
    } else if cat == 4.0 {
        format!("{idx_s} pets! best day ever")
    } else {
        format!("fetch #{idx_s}! again?")
    };
    Ok(s)
}
