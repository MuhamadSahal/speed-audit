// Pure music theory, sequencer, noise DSP, and EQ math for SPEEDFIX // LAB (bridged via rust-anything)

const C2 = 65.41;
const F2 = 87.31;
const G2 = 98.00;
const A2 = 110.00;
const C3 = 130.81;
const D3 = 146.83;
const E3 = 164.81;
const C4 = 261.63;
const D4 = 293.66;
const E4 = 329.63;
const G4 = 392.00;
const A4 = 440.00;
const B4 = 493.88;
const C5 = 523.25;
const D5 = 587.33;
const E5 = 659.25;
const FS5 = 739.99;
const G5 = 783.99;
const A5 = 880.00;
const B5 = 987.77;

const MUSIC_CHORDS = [
  [C3, E4, G4, B4, D5],
  [A2, E4, G4, B4, C5],
  [F2, E4, A4, B4, C5],
  [G2, D4, E4, G4, B4],
  [E3, D4, G4, B4, E5],
  [A2, C4, E4, G4, B4],
  [D3, C4, E4, A4, D5],
  [G2, D4, E4, A4, B4]
];

const MUSIC_MELODY = [
  E5, 0, G5, 0, B5, 0, G5, E5,
  C5, 0, 0, D5, E5, 0, G5, 0,
  FS5, 0, E5, 0, C5, 0, 0, D5,
  E5, 0, D5, 0, B4, 0, 0, 0,
  G5, 0, E5, 0, B5, 0, A5, 0,
  E5, 0, C5, 0, G5, 0, E5, 0,
  D5, 0, E5, 0, FS5, 0, G5, 0,
  A5, 0, G5, 0, E5, 0, D5, 0
];

const CHORD_TONES = [C4, E4, G4, B4];
const HARMONIES = [E4, G4, B4, D5];
const CLICK_SCALE = [C4, D4, E4, G4, A4, C5, D5, E5];
const SECTION_NOTES = [C5, D5, E5, G5, A5];

/**
 * Look up one step of the 64-step C Lydian looping music track.
 * Returns [keyTrig, keyDur, keyGain, k0, k1, k2, k3, bassTrig, bassFreq, melFreq, shakerTrig].
 * @param {number} stepIdx
 * @returns {Float64Array}
 */
export function getMusicStep(stepIdx) {
  const raw = Number.isFinite(stepIdx) ? Math.trunc(stepIdx) : 0;
  const s = ((raw % 64) + 64) % 64;
  const barIdx = Math.floor(s / 8);
  const barStep = s % 8;
  const chord = MUSIC_CHORDS[barIdx];

  const keyTrig = barStep === 0 || barStep === 5 ? 1 : 0;
  const keyDur = barStep === 0 ? 1.6 : (barStep === 5 ? 0.65 : 0);
  const keyGain = barStep === 0 ? 0.03 : (barStep === 5 ? 0.018 : 0);
  const bassTrig = barStep === 0 || barStep === 3 || barStep === 6 ? 1 : 0;
  const melFreq = MUSIC_MELODY[s];
  const shakerTrig = barStep === 2 || barStep === 6 ? 1 : 0;

  return new Float64Array([
    keyTrig,
    keyDur,
    keyGain,
    chord[1],
    chord[2],
    chord[3],
    chord[4],
    bassTrig,
    chord[0],
    melFreq,
    shakerTrig
  ]);
}

/**
 * Return synth frequencies, gains, and bend ratio for a breaker switch event.
 * @param {number} index
 * @param {boolean} on
 * @returns {Float64Array}
 */
export function getBreakerSynth(index, on) {
  const raw = Number.isFinite(index) ? Math.trunc(index) : 0;
  const i = Math.max(0, Math.min(3, raw));
  const tone = CHORD_TONES[i];
  const harmony = HARMONIES[i];
  if (on) {
    return new Float64Array([tone, harmony, 0.14, 0.09, 1]);
  }
  return new Float64Array([tone * 0.75, 0, 0.09, 0, 0.92]);
}

/**
 * Return the next note frequency in the ascending click scale.
 * @param {number} clickIdx
 * @returns {number}
 */
export function getClickScaleFreq(clickIdx) {
  const raw = Number.isFinite(clickIdx) ? Math.trunc(clickIdx) : 0;
  return CLICK_SCALE[((raw % 8) + 8) % 8];
}

/**
 * Return the bell frequency for a page section index (0..4).
 * @param {number} sectionIdx
 * @returns {number}
 */
export function getSectionBellFreq(sectionIdx) {
  const raw = Number.isFinite(sectionIdx) ? Math.trunc(sectionIdx) : 0;
  return SECTION_NOTES[((raw % 5) + 5) % 5];
}

/**
 * Generate deterministic white noise samples in [-1, 1] using mulberry32.
 * @param {number} offset
 * @param {number} count
 * @param {number} seed
 * @returns {Float64Array}
 */
export function generateWhiteNoiseChunk(offset, count, seed) {
  const rawOff = Number.isFinite(offset) ? Math.trunc(offset) : 0;
  const rawCnt = Number.isFinite(count) ? Math.trunc(count) : 0;
  const rawSeed = Number.isFinite(seed) ? Math.trunc(seed) : 0;
  const start = Math.max(0, rawOff);
  const n = Math.max(0, Math.min(512, rawCnt));

  let s = (rawSeed ^ Math.imul(start + 1, 0x9e3779b1)) >>> 0;
  const out = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    const rnd = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    out[i] = rnd * 2 - 1;
  }
  return out;
}

/**
 * Generate deterministic brown noise samples with trailing state value at out[n].
 * @param {number} offset
 * @param {number} count
 * @param {number} seed
 * @param {number} initLast
 * @returns {Float64Array}
 */
export function generateBrownNoiseChunk(offset, count, seed, initLast) {
  const rawOff = Number.isFinite(offset) ? Math.trunc(offset) : 0;
  const rawCnt = Number.isFinite(count) ? Math.trunc(count) : 0;
  const rawSeed = Number.isFinite(seed) ? Math.trunc(seed) : 0;
  const start = Math.max(0, rawOff);
  const n = Math.max(0, Math.min(512, rawCnt));
  let last = Number.isFinite(initLast) ? initLast : 0;

  let s = (rawSeed ^ Math.imul(start + 1, 0x9e3779b1)) >>> 0;
  const out = new Float64Array(n + 1);
  for (let i = 0; i < n; i++) {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    const rnd = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    const r = rnd * 2 - 1;
    last = (last + 0.02 * r) / 1.02;
    out[i] = last * 3.5;
  }
  out[n] = last;
  return out;
}

/**
 * Smooth analyser frequency bytes into the global level and 4 EQ bar scales.
 * @param {number} avgByte
 * @param {number} bin2
 * @param {number} bin4
 * @param {number} bin7
 * @param {number} bin11
 * @param {number} prevSmooth
 * @returns {Float64Array}
 */
export function computeEqBars(avgByte, bin2, bin4, bin7, bin11, prevSmooth) {
  const ab = Number.isFinite(avgByte) ? avgByte : 0;
  const ps = Number.isFinite(prevSmooth) ? prevSmooth : 0;
  const b2 = Number.isFinite(bin2) ? bin2 : 0;
  const b4 = Number.isFinite(bin4) ? bin4 : 0;
  const b7 = Number.isFinite(bin7) ? bin7 : 0;
  const b11 = Number.isFinite(bin11) ? bin11 : 0;

  const avg = ab / 255;
  const smooth = ps * 0.72 + avg * 0.28;
  const bar = (v) => Math.max(0.2, Math.min(1, (v / 255) * 1.4 + smooth * 0.4));

  return new Float64Array([smooth, bar(b2), bar(b4), bar(b7), bar(b11)]);
}

/**
 * Export C2/G2 drone check helper to keep constants referenced clearly.
 * @param {number} idx
 * @returns {number}
 */
export function getDroneFreq(idx) {
  return idx === 1 ? G2 : C2;
}
