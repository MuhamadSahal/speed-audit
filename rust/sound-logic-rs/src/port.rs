//! The Rust port of `sound-logic.mjs`.
//!
//! Verified against the original JS behavior via `rust-anything record/diff/fuzz/gate`.

#![forbid(unsafe_code)]

const C2: f64 = 65.41;
const F2: f64 = 87.31;
const G2: f64 = 98.00;
const A2: f64 = 110.00;
const C3: f64 = 130.81;
const D3: f64 = 146.83;
const E3: f64 = 164.81;
const C4: f64 = 261.63;
const D4: f64 = 293.66;
const E4: f64 = 329.63;
const G4: f64 = 392.00;
const A4: f64 = 440.00;
const B4: f64 = 493.88;
const C5: f64 = 523.25;
const D5: f64 = 587.33;
const E5: f64 = 659.25;
const FS5: f64 = 739.99;
const G5: f64 = 783.99;
const A5: f64 = 880.00;
const B5: f64 = 987.77;

const MUSIC_CHORDS: [[f64; 5]; 8] = [
    [C3, E4, G4, B4, D5],
    [A2, E4, G4, B4, C5],
    [F2, E4, A4, B4, C5],
    [G2, D4, E4, G4, B4],
    [E3, D4, G4, B4, E5],
    [A2, C4, E4, G4, B4],
    [D3, C4, E4, A4, D5],
    [G2, D4, E4, A4, B4],
];

const MUSIC_MELODY: [f64; 64] = [
    E5, 0.0, G5, 0.0, B5, 0.0, G5, E5, C5, 0.0, 0.0, D5, E5, 0.0, G5, 0.0, FS5, 0.0, E5, 0.0, C5,
    0.0, 0.0, D5, E5, 0.0, D5, 0.0, B4, 0.0, 0.0, 0.0, G5, 0.0, E5, 0.0, B5, 0.0, A5, 0.0, E5, 0.0,
    C5, 0.0, G5, 0.0, E5, 0.0, D5, 0.0, E5, 0.0, FS5, 0.0, G5, 0.0, A5, 0.0, G5, 0.0, E5, 0.0, D5,
    0.0,
];

const CHORD_TONES: [f64; 4] = [C4, E4, G4, B4];
const HARMONIES: [f64; 4] = [E4, G4, B4, D5];
const CLICK_SCALE: [f64; 8] = [C4, D4, E4, G4, A4, C5, D5, E5];
const SECTION_NOTES: [f64; 5] = [C5, D5, E5, G5, A5];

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

fn js_to_u32(v: f64) -> u32 {
    if !v.is_finite() || v == 0.0 {
        return 0;
    }
    let rem = v.trunc().rem_euclid(4_294_967_296.0);
    rem as u32
}

/// Port of `getMusicStep` (`sound-logic.mjs:57`).
pub fn get_music_step(step_idx: f64) -> Result<Vec<f64>, String> {
    let raw = if step_idx.is_finite() {
        step_idx.trunc()
    } else {
        0.0
    };
    let s = raw.rem_euclid(64.0) as usize;
    let bar_idx = s / 8;
    let bar_step = s % 8;
    let chord = MUSIC_CHORDS[bar_idx];

    let key_trig = if bar_step == 0 || bar_step == 5 {
        1.0
    } else {
        0.0
    };
    let key_dur = if bar_step == 0 {
        1.6
    } else if bar_step == 5 {
        0.65
    } else {
        0.0
    };
    let key_gain = if bar_step == 0 {
        0.03
    } else if bar_step == 5 {
        0.018
    } else {
        0.0
    };
    let bass_trig = if bar_step == 0 || bar_step == 3 || bar_step == 6 {
        1.0
    } else {
        0.0
    };
    let mel_freq = MUSIC_MELODY[s];
    let shaker_trig = if bar_step == 2 || bar_step == 6 {
        1.0
    } else {
        0.0
    };

    Ok(vec![
        key_trig,
        key_dur,
        key_gain,
        chord[1],
        chord[2],
        chord[3],
        chord[4],
        bass_trig,
        chord[0],
        mel_freq,
        shaker_trig,
    ])
}

/// Port of `getBreakerSynth` (`sound-logic.mjs:92`).
pub fn get_breaker_synth(index: f64, on: bool) -> Result<Vec<f64>, String> {
    let raw = if index.is_finite() {
        index.trunc() as i64
    } else {
        0
    };
    let i = raw.clamp(0, 3) as usize;
    let tone = CHORD_TONES[i];
    let harmony = HARMONIES[i];
    if on {
        Ok(vec![tone, harmony, 0.14, 0.09, 1.0])
    } else {
        Ok(vec![tone * 0.75, 0.0, 0.09, 0.0, 0.92])
    }
}

/// Port of `getClickScaleFreq` (`sound-logic.mjs:108`).
pub fn get_click_scale_freq(click_idx: f64) -> Result<f64, String> {
    let raw = if click_idx.is_finite() {
        click_idx.trunc()
    } else {
        0.0
    };
    Ok(CLICK_SCALE[raw.rem_euclid(8.0) as usize])
}

/// Port of `getSectionBellFreq` (`sound-logic.mjs:118`).
pub fn get_section_bell_freq(section_idx: f64) -> Result<f64, String> {
    let raw = if section_idx.is_finite() {
        section_idx.trunc()
    } else {
        0.0
    };
    Ok(SECTION_NOTES[raw.rem_euclid(5.0) as usize])
}

/// Port of `generateWhiteNoiseChunk` (`sound-logic.mjs:130`).
pub fn generate_white_noise_chunk(offset: f64, count: f64, seed: f64) -> Result<Vec<f64>, String> {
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
    let raw_seed = if seed.is_finite() { seed.trunc() } else { 0.0 };
    let start = raw_off.max(0.0);
    let n = raw_cnt.clamp(0.0, 512.0) as usize;

    let mut s: u32 = js_to_u32(raw_seed) ^ js_to_u32(start + 1.0).wrapping_mul(0x9e37_79b1);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        s = s.wrapping_add(0x6d2b_79f5);
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        let rnd = f64::from(t ^ (t >> 14)) / 4_294_967_296.0;
        out.push(rnd * 2.0 - 1.0);
    }
    Ok(out)
}

/// Port of `generateBrownNoiseChunk` (`sound-logic.mjs:157`).
pub fn generate_brown_noise_chunk(
    offset: f64,
    count: f64,
    seed: f64,
    init_last: f64,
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
    let raw_seed = if seed.is_finite() { seed.trunc() } else { 0.0 };
    let start = raw_off.max(0.0);
    let n = raw_cnt.clamp(0.0, 512.0) as usize;
    let mut last = if init_last.is_finite() {
        init_last
    } else {
        0.0
    };

    let mut s: u32 = js_to_u32(raw_seed) ^ js_to_u32(start + 1.0).wrapping_mul(0x9e37_79b1);
    let mut out = Vec::with_capacity(n + 1);
    for _ in 0..n {
        s = s.wrapping_add(0x6d2b_79f5);
        let mut t = (s ^ (s >> 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        let rnd = f64::from(t ^ (t >> 14)) / 4_294_967_296.0;
        let r = rnd * 2.0 - 1.0;
        last = (last + 0.02 * r) / 1.02;
        out.push(last * 3.5);
    }
    out.push(last);
    Ok(out)
}

/// Port of `computeEqBars` (`sound-logic.mjs:190`).
pub fn compute_eq_bars(
    avg_byte: f64,
    bin2: f64,
    bin4: f64,
    bin7: f64,
    bin11: f64,
    prev_smooth: f64,
) -> Result<Vec<f64>, String> {
    let ab = if avg_byte.is_finite() { avg_byte } else { 0.0 };
    let ps = if prev_smooth.is_finite() {
        prev_smooth
    } else {
        0.0
    };
    let b2 = if bin2.is_finite() { bin2 } else { 0.0 };
    let b4 = if bin4.is_finite() { bin4 } else { 0.0 };
    let b7 = if bin7.is_finite() { bin7 } else { 0.0 };
    let b11 = if bin11.is_finite() { bin11 } else { 0.0 };

    let avg = ab / 255.0;
    let smooth = ps * 0.72 + avg * 0.28;
    let bar = |v: f64| js_clamp((v / 255.0) * 1.4 + smooth * 0.4, 0.2, 1.0);

    Ok(vec![smooth, bar(b2), bar(b4), bar(b7), bar(b11)])
}

/// Port of `getDroneFreq` (`sound-logic.mjs:210`).
pub fn get_drone_freq(idx: f64) -> Result<f64, String> {
    Ok(if idx == 1.0 { G2 } else { C2 })
}
