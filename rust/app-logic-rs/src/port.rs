//! The Rust port of `app-logic.mjs`.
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

/// Port of `formatPatchDiff` (`app-logic.mjs:11`).
pub fn format_patch_diff(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, String> {
    let l1 = if sw1 {
        "<img src=\"/hero.avif\" fetchpriority=\"high\" decoding=\"async\" alt=\"Dashboard\">"
    } else {
        "- <img src=\"/hero.png\" loading=\"lazy\">"
    };
    let l2 = if sw2 {
        "<script src=\"/ui.js\" defer></script>"
    } else {
        "- <script src=\"/ui.js\"></script>"
    };
    let l3 = if sw3 {
        "width=\"1200\" height=\"675\" /* CLS -> 0.01 */"
    } else {
        "- /* no intrinsic width/height -> CLS 0.19 */"
    };
    let l4 = if sw4 {
        ":focus-visible { outline: 3px solid #0d47c4; } /* 0 AA errs */"
    } else {
        "- .muted { color: #9ca3af; } /* 2.54:1 FAIL */"
    };
    Ok(format!("{l1}\n{l2}\n{l3}\n{l4}"))
}

/// Port of `formatPatchTitle` (`app-logic.mjs:44`).
pub fn format_patch_title(sw1: bool, sw2: bool, sw3: bool, sw4: bool) -> Result<String, String> {
    if sw1 && sw2 && sw3 && sw4 {
        Ok("ALL 4 PATCHES ACTIVE // READY TO SHIP".to_string())
    } else {
        Ok("LIVE PATCH DIFF // FLIP SWITCHES TO APPLY".to_string())
    }
}

/// Port of `formatTabTitle` (`app-logic.mjs:56`).
pub fn format_tab_title(total_ms: f64, is_hidden: bool) -> Result<String, String> {
    let raw = finite_or_zero(total_ms);
    let ms = raw.clamp(0.0, 99_999.0);
    let scaled = ((ms / 1000.0) * 100.0 + 0.5).floor() as u64;
    let whole = scaled / 100;
    let frac = scaled % 100;
    let sec = format!("{whole}.{frac:02}");
    let is_good = ms <= 2500.0;
    if is_hidden {
        if is_good {
            Ok(format!("\u{2713} {sec}s Ready \u{00b7} SPEEDFIX"))
        } else {
            Ok(format!("\u{26a1} Still {sec}s? \u{00b7} SPEEDFIX"))
        }
    } else {
        let state = if is_good { "PASS" } else { "FAIL" };
        Ok(format!("{sec}s {state} \u{00b7} SPEEDFIX // LAB"))
    }
}

/// Port of `computeScrollPct` (`app-logic.mjs:77`).
pub fn compute_scroll_pct(
    scroll_y: f64,
    scroll_height: f64,
    inner_height: f64,
) -> Result<f64, String> {
    let y = finite_or_zero(scroll_y);
    let sh = finite_or_zero(scroll_height);
    let ih = finite_or_zero(inner_height);
    let max_scroll = js_max(sh - ih, 1.0);
    Ok(js_clamp(y / max_scroll, 0.0, 1.0))
}

/// Port of `computeTilt` (`app-logic.mjs:97`).
#[allow(clippy::too_many_arguments)]
pub fn compute_tilt(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_rot_x: f64,
    max_rot_y: f64,
) -> Result<Vec<f64>, String> {
    let cx = finite_or_zero(client_x);
    let cy = finite_or_zero(client_y);
    let l = finite_or_zero(left);
    let t = finite_or_zero(top);
    let w = finite_or_zero(width);
    let h = finite_or_zero(height);
    let mrx = if max_rot_x.is_finite() {
        max_rot_x.abs()
    } else {
        0.0
    };
    let mry = if max_rot_y.is_finite() {
        max_rot_y.abs()
    } else {
        0.0
    };

    if w <= 0.0 || h <= 0.0 {
        return Ok(vec![0.0, 0.0, 50.0, 50.0]);
    }
    let px = (cx - l) / w;
    let py = (cy - t) / h;
    let rot_y = js_clamp((px - 0.5) * (mry * 2.0), -mry, mry);
    let rot_x = js_clamp((0.5 - py) * (mrx * 2.0), -mrx, mrx);
    let gx = js_clamp(px, 0.0, 1.0) * 100.0;
    let gy = js_clamp(py, 0.0, 1.0) * 100.0;
    Ok(vec![rot_x, rot_y, gx, gy])
}

/// Port of `computeMagnetic` (`app-logic.mjs:131`).
#[allow(clippy::too_many_arguments)]
pub fn compute_magnetic(
    client_x: f64,
    client_y: f64,
    left: f64,
    top: f64,
    width: f64,
    height: f64,
    max_x: f64,
    max_y: f64,
) -> Result<Vec<f64>, String> {
    let cx = finite_or_zero(client_x);
    let cy = finite_or_zero(client_y);
    let l = finite_or_zero(left);
    let t = finite_or_zero(top);
    let w = finite_or_zero(width);
    let h = finite_or_zero(height);
    let mx = if max_x.is_finite() { max_x.abs() } else { 0.0 };
    let my = if max_y.is_finite() { max_y.abs() } else { 0.0 };

    if w <= 0.0 || h <= 0.0 {
        return Ok(vec![0.0, 0.0]);
    }
    let dx = js_clamp(((cx - (l + w / 2.0)) / (w / 2.0)) * mx, -mx, mx);
    let dy = js_clamp(((cy - (t + h / 2.0)) / (h / 2.0)) * my, -my, my);
    Ok(vec![dx, dy])
}

/// Port of `stepReticleLerp` (`app-logic.mjs:158`).
pub fn step_reticle_lerp(
    cur_x: f64,
    cur_y: f64,
    target_x: f64,
    target_y: f64,
    factor: f64,
) -> Result<Vec<f64>, String> {
    let cx = finite_or_zero(cur_x);
    let cy = finite_or_zero(cur_y);
    let tx = finite_or_zero(target_x);
    let ty = finite_or_zero(target_y);
    let raw_f = if factor.is_finite() { factor } else { 0.24 };
    let f = js_clamp(raw_f, 0.01, 1.0);

    let nx = cx + (tx - cx) * f;
    let ny = cy + (ty - cy) * f;
    let active = if (tx - nx).abs() > 0.2 || (ty - ny).abs() > 0.2 {
        1.0
    } else {
        0.0
    };
    Ok(vec![nx, ny, active])
}

/// Port of `formatSelfAudit` (`app-logic.mjs:184`).
#[allow(clippy::too_many_arguments)]
pub fn format_self_audit(
    hostname: String,
    ttfb: f64,
    dom_ready: f64,
    transfer_kb: String,
    dom_nodes: f64,
    script_count: f64,
    tracker_count: f64,
    sw_active: bool,
) -> Result<String, String> {
    let fmt_trunc = |v: f64| {
        if v.is_finite() {
            let t = v.trunc();
            crate::js::number_to_string(if t == 0.0 { 0.0 } else { t })
        } else {
            "0".to_string()
        }
    };
    let t = fmt_trunc(ttfb);
    let d = fmt_trunc(dom_ready);
    let nodes = fmt_trunc(dom_nodes);
    let scripts = fmt_trunc(script_count);
    let trackers = fmt_trunc(tracker_count);
    let unit = if transfer_kb == "cached" { "" } else { " KB" };
    let sw = if sw_active { "ACTIVE" } else { "REGISTERED" };

    Ok(format!(
        "LIVE SELF-AUDIT // {hostname}\n\
         \u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\u{2500}\n\
         TTFB:               {t} ms\n\
         DOM Ready:          {d} ms\n\
         Transfer Size:      {transfer_kb}{unit}\n\
         DOM Nodes:          {nodes}\n\
         Scripts:            {scripts} (module boot, 0 inline)\n\
         3rd-Party Trackers: {trackers}\n\
         Service Worker:     {sw}\n\
         Runtime:            100% Pure Rust/WASM (5/5 rust-anything crates gated)\n\
         Status:             VERIFIED CLEAN"
    ))
}
