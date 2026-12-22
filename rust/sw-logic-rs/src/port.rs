//! The Rust port of `sw-logic.mjs`.
//!
//! Verified against the original JS behavior via `rust-anything record/diff/fuzz/gate`.

#![forbid(unsafe_code)]

/// Port of `classifySwRequest` (`sw-logic.mjs:12`).
pub fn classify_sw_request(
    method: String,
    req_origin: String,
    self_origin: String,
    mode: String,
    pathname: String,
) -> Result<f64, String> {
    if method != "GET" || req_origin != self_origin {
        return Ok(0.0);
    }
    if mode == "navigate" {
        return Ok(1.0);
    }
    if pathname.ends_with("/favicon.svg")
        || pathname.ends_with("/offline.html")
        || pathname.ends_with("/speedfix_web_bg.wasm")
    {
        return Ok(2.0);
    }
    Ok(0.0)
}

/// Port of `shouldDeleteCache` (`sw-logic.mjs:32`).
pub fn should_delete_cache(cache_key: String, active_cache: String) -> Result<bool, String> {
    Ok(cache_key != active_cache)
}
