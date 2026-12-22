//! The Rust port of `core.mjs`.
//!
//! Verified against the original JS behavior via `rust-anything record/diff/fuzz/gate`.

#![forbid(unsafe_code)]

const BASE_ROWS: [&str; 16] = [
    ".... .... .... ....",
    "..kk .... .... kk..",
    ".kdd k... ...k ddk.",
    ".kdd okkk kkko ddk.",
    ".koo oooo oooo ook.",
    "kooo oooo oooo oook",
    "koow nooo ooow nook",
    "koon nooo ooon nook",
    "kpoo occn ncco oopk",
    ".koo occc ccco ook.",
    "..kd dddm mddd dk..",
    "..ko cccc cccc ok..",
    "..ko occc ccco ok..",
    "..ko oooo oooo ok..",
    "..ko ok.. ..ko ok..",
    "..kk kk.. ..kk kk..",
];

const BLINK_R6: &str = "kooo oooo oooo oook";
const HAPPY_R6: &str = "kooo nooo ooon oook";
const HAPPY_R7: &str = "koon onoo oono nook";
const TONGUE_R9: &str = ".koo occp pcco ook.";
const WAG_A_R10: &str = "..kd dddm mddd dk.o";
const WAG_A_R11: &str = "..ko cccc cccc oko.";
const WAG_B_R11: &str = "..ko cccc cccc okoo";
const LEGS_B_R14: &str = "...k ok.. ..ko k...";
const LEGS_B_R15: &str = "...k k... ...k k...";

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

fn js_to_u32(v: f64) -> u32 {
    if !v.is_finite() || v == 0.0 {
        return 0;
    }
    let rem = v.trunc().rem_euclid(4_294_967_296.0);
    rem as u32
}

/// Port of `computeLcpMetrics` (`core.mjs:42`).
pub fn compute_lcp_metrics(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<Vec<f64>, String> {
    let ttfb: f64 = if sw2 { 580.0 } else { 620.0 };
    let delay: f64 = if sw1 { 140.0 } else { 1420.0 };
    let load: f64 = if sw1 { 920.0 } else { 1680.0 };
    let render: f64 = if sw2 { 160.0 } else { 880.0 };
    let total = ttfb + delay + load + render;
    let is_good = if total <= 2500.0 { 1.0 } else { 0.0 };

    // Positive ratios: floor(x + 0.5) matches JS Math.round (halves up).
    let round_pct = |part: f64| ((part / total) * 100.0 + 0.5).floor();

    let cls = if sw3 { 0.01 } else { 0.19 };
    let inp = if sw2 { 110.0 } else { 260.0 };
    let wcag = if sw4 { 0.0 } else { 7.0 };

    Ok(vec![
        ttfb,
        delay,
        load,
        render,
        total,
        is_good,
        round_pct(ttfb),
        round_pct(delay),
        round_pct(load),
        round_pct(render),
        cls,
        inp,
        wcag,
    ])
}

/// Port of `computeOdometerMs` (`core.mjs:89`).
pub fn compute_odometer_ms(
    start_ms: f64,
    target_ms: f64,
    elapsed_ms: f64,
    duration_ms: f64,
) -> Result<f64, String> {
    let s = finite_or_zero(start_ms);
    let t = finite_or_zero(target_ms);
    let e = finite_or_zero(elapsed_ms);
    let d = finite_or_zero(duration_ms);

    if d <= 0.0 {
        return Ok(t);
    }
    let p = (e / d).clamp(0.0, 1.0);
    let q = 1.0 - p;
    let eased = 1.0 - q * q * q;
    Ok(s + (t - s) * eased)
}

/// Port of `stepPetFall` (`core.mjs:112`).
pub fn step_pet_fall(
    lift: f64,
    vy: f64,
    x: f64,
    vx: f64,
    min_x: f64,
    max_x: f64,
    gravity: f64,
) -> Result<Vec<f64>, String> {
    let cur_lift = finite_or_zero(lift);
    let cur_vy = finite_or_zero(vy);
    let cur_x = finite_or_zero(x);
    let cur_vx = finite_or_zero(vx);
    let a = finite_or_zero(min_x);
    let b = finite_or_zero(max_x);
    let g = finite_or_zero(gravity);

    let lo = js_min(a, b);
    let hi = js_max(a, b);

    let next_vy = cur_vy + g;
    let mut next_lift = cur_lift - next_vy;
    let mut next_x = cur_x + cur_vx;
    let mut next_vx = cur_vx;

    if next_x < lo {
        next_x = lo;
        next_vx = next_vx.abs() * 0.5;
    } else if next_x > hi {
        next_x = hi;
        next_vx = -next_vx.abs() * 0.5;
    }

    next_vx *= 0.985;
    let mut dangle = (next_vx * 2.2).clamp(-18.0, 18.0);
    let landed = if next_lift <= 0.0 { 1.0 } else { 0.0 };
    let mut impact = 0.0;

    if landed == 1.0 {
        next_lift = 0.0;
        dangle = 0.0;
        impact = (next_vy / 20.0).clamp(0.45, 1.0);
    }

    Ok(vec![
        next_lift, next_vy, next_x, next_vx, dangle, landed, impact,
    ])
}

/// Port of `composeByteSprite` (`core.mjs:159`).
pub fn compose_byte_sprite(
    eyes_mode: f64,
    mouth_mode: f64,
    tail_mode: f64,
    legs_mode: f64,
) -> Result<String, String> {
    let e = if eyes_mode.is_finite() {
        eyes_mode.trunc()
    } else {
        0.0
    };
    let m = if mouth_mode.is_finite() {
        mouth_mode.trunc()
    } else {
        0.0
    };
    let t = if tail_mode.is_finite() {
        tail_mode.trunc()
    } else {
        0.0
    };
    let l = if legs_mode.is_finite() {
        legs_mode.trunc()
    } else {
        0.0
    };

    let mut rows = BASE_ROWS;
    if e == 1.0 {
        rows[6] = BLINK_R6;
    } else if e == 2.0 {
        rows[6] = HAPPY_R6;
        rows[7] = HAPPY_R7;
    }
    if m == 1.0 {
        rows[9] = TONGUE_R9;
    }
    if t == 1.0 {
        rows[10] = WAG_A_R10;
        rows[11] = WAG_A_R11;
    } else if t == 2.0 {
        rows[11] = WAG_B_R11;
    }
    if l == 1.0 {
        rows[14] = LEGS_B_R14;
        rows[15] = LEGS_B_R15;
    }

    let mut out = String::with_capacity(256);
    for row in rows {
        for ch in row.bytes() {
            if ch != b' ' {
                out.push(ch as char);
            }
        }
    }
    Ok(out)
}

/// Port of `generateReverbChunk` (`core.mjs:202`).
pub fn generate_reverb_chunk(
    offset: f64,
    count: f64,
    total_len: f64,
    seed: f64,
    decay_exp: f64,
) -> Result<Vec<f64>, String> {
    let raw_off = if offset.is_finite() {
        offset.trunc()
    } else {
        0.0
    };
    let raw_cnt = if count.is_finite() {
        count.trunc()
    } else {
        0.0
    };
    let raw_tot = if total_len.is_finite() {
        total_len.trunc()
    } else {
        1.0
    };
    let raw_seed = if seed.is_finite() { seed.trunc() } else { 0.0 };
    let raw_exp = if decay_exp.is_finite() {
        decay_exp
    } else {
        2.5
    };

    let start = raw_off.max(0.0);
    let n = raw_cnt.clamp(0.0, 512.0) as usize;
    let total = raw_tot.max(1.0);
    let exp = raw_exp.clamp(0.1, 10.0);

    let mut s: u32 = js_to_u32(raw_seed) ^ js_to_u32(start + 1.0).wrapping_mul(0x9e37_79b1);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        s = s.wrapping_add(0x6d2b_79f5);
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        let rnd = f64::from(t ^ (t >> 14)) / 4_294_967_296.0;
        let idx = (start + (i as f64)).min(total);
        let decay = (1.0 - idx / total).powf(exp);
        out.push((rnd * 2.0 - 1.0) * decay);
    }
    Ok(out)
}
