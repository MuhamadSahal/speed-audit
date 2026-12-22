// Pure, deterministic compute core for SPEEDFIX // LAB (bridged to Rust/WASM via rust-anything)

const BASE_ROWS = [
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
  "..kk kk.. ..kk kk.."
];

const VARIANTS = {
  blinkR6: "kooo oooo oooo oook",
  happyR6: "kooo nooo ooon oook",
  happyR7: "koon onoo oono nook",
  tongueR9: ".koo occp pcco ook.",
  wagAR10: "..kd dddm mddd dk.o",
  wagAR11: "..ko cccc cccc oko.",
  wagBR11: "..ko cccc cccc okoo",
  legsBR14: "...k ok.. ..ko k...",
  legsBR15: "...k k... ...k k..."
};

/**
 * Compute all LCP telemetry metrics from the 4 breaker switches.
 * @param {boolean} sw1
 * @param {boolean} sw2
 * @param {boolean} sw3
 * @param {boolean} sw4
 * @returns {number[]}
 */
export function computeLcpMetrics(sw1, sw2, sw3, sw4) {
  const b1 = Boolean(sw1);
  const b2 = Boolean(sw2);
  const b3 = Boolean(sw3);
  const b4 = Boolean(sw4);

  const ttfb = 620 - (b2 ? 40 : 0);
  const delay = b1 ? 140 : 1420;
  const load = b1 ? 920 : 1680;
  const render = b2 ? 160 : 880;
  const total = ttfb + delay + load + render;
  const isGood = total <= 2500 ? 1 : 0;

  const ttfbShare = Math.round((ttfb / total) * 100);
  const delayShare = Math.round((delay / total) * 100);
  const loadShare = Math.round((load / total) * 100);
  const renderShare = Math.round((render / total) * 100);

  const cls = b3 ? 0.01 : 0.19;
  const inp = b2 ? 110 : 260;
  const wcag = b4 ? 0 : 7;

  return new Float64Array([
    ttfb,
    delay,
    load,
    render,
    total,
    isGood,
    ttfbShare,
    delayShare,
    loadShare,
    renderShare,
    cls,
    inp,
    wcag
  ]);
}

/**
 * Ease an odometer numeric readout using cubic ease-out.
 * @param {number} startMs
 * @param {number} targetMs
 * @param {number} elapsedMs
 * @param {number} durationMs
 * @returns {number}
 */
export function computeOdometerMs(startMs, targetMs, elapsedMs, durationMs) {
  const s = Number.isFinite(startMs) ? startMs : 0;
  const t = Number.isFinite(targetMs) ? targetMs : 0;
  const e = Number.isFinite(elapsedMs) ? elapsedMs : 0;
  const d = Number.isFinite(durationMs) ? durationMs : 0;

  if (d <= 0) return t;
  const p = Math.max(0, Math.min(1, e / d));
  const eased = 1 - Math.pow(1 - p, 3);
  return s + (t - s) * eased;
}

/**
 * Step BYTE's falling physics for one animation frame.
 * @param {number} lift
 * @param {number} vy
 * @param {number} x
 * @param {number} vx
 * @param {number} minX
 * @param {number} maxX
 * @param {number} gravity
 * @returns {number[]}
 */
export function stepPetFall(lift, vy, x, vx, minX, maxX, gravity) {
  const curLift = Number.isFinite(lift) ? lift : 0;
  const curVy = Number.isFinite(vy) ? vy : 0;
  const curX = Number.isFinite(x) ? x : 0;
  const curVx = Number.isFinite(vx) ? vx : 0;
  const a = Number.isFinite(minX) ? minX : 0;
  const b = Number.isFinite(maxX) ? maxX : 0;
  const g = Number.isFinite(gravity) ? gravity : 0;

  const lo = Math.min(a, b);
  const hi = Math.max(a, b);

  const nextVy = curVy + g;
  let nextLift = curLift - nextVy;
  let nextX = curX + curVx;
  let nextVx = curVx;

  if (nextX < lo) {
    nextX = lo;
    nextVx = Math.abs(nextVx) * 0.5;
  } else if (nextX > hi) {
    nextX = hi;
    nextVx = -Math.abs(nextVx) * 0.5;
  }

  nextVx *= 0.985;
  let dangle = Math.max(-18, Math.min(18, nextVx * 2.2));
  const landed = nextLift <= 0 ? 1 : 0;
  let impact = 0;

  if (landed === 1) {
    nextLift = 0;
    dangle = 0;
    impact = Math.max(0.45, Math.min(1, nextVy / 20));
  }

  return new Float64Array([nextLift, nextVy, nextX, nextVx, dangle, landed, impact]);
}

/**
 * Compose BYTE's 16x16 pixel sprite into a flat 256-character string.
 * @param {number} eyesMode
 * @param {number} mouthMode
 * @param {number} tailMode
 * @param {number} legsMode
 * @returns {string}
 */
export function composeByteSprite(eyesMode, mouthMode, tailMode, legsMode) {
  const e = Number.isFinite(eyesMode) ? Math.trunc(eyesMode) : 0;
  const m = Number.isFinite(mouthMode) ? Math.trunc(mouthMode) : 0;
  const t = Number.isFinite(tailMode) ? Math.trunc(tailMode) : 0;
  const l = Number.isFinite(legsMode) ? Math.trunc(legsMode) : 0;

  const rows = BASE_ROWS.slice();
  if (e === 1) {
    rows[6] = VARIANTS.blinkR6;
  } else if (e === 2) {
    rows[6] = VARIANTS.happyR6;
    rows[7] = VARIANTS.happyR7;
  }
  if (m === 1) {
    rows[9] = VARIANTS.tongueR9;
  }
  if (t === 1) {
    rows[10] = VARIANTS.wagAR10;
    rows[11] = VARIANTS.wagAR11;
  } else if (t === 2) {
    rows[11] = VARIANTS.wagBR11;
  }
  if (l === 1) {
    rows[14] = VARIANTS.legsBR14;
    rows[15] = VARIANTS.legsBR15;
  }

  let out = "";
  for (let i = 0; i < 16; i++) {
    out += rows[i].replace(/ /g, "");
  }
  return out;
}

/**
 * Generate a deterministic chunk of exponentially decaying reverb impulse noise (mulberry32).
 * @param {number} offset
 * @param {number} count
 * @param {number} totalLen
 * @param {number} seed
 * @param {number} decayExp
 * @returns {number[]}
 */
export function generateReverbChunk(offset, count, totalLen, seed, decayExp) {
  const rawOff = Number.isFinite(offset) ? Math.trunc(offset) : 0;
  const rawCnt = Number.isFinite(count) ? Math.trunc(count) : 0;
  const rawTot = Number.isFinite(totalLen) ? Math.trunc(totalLen) : 1;
  const rawSeed = Number.isFinite(seed) ? Math.trunc(seed) : 0;
  const rawExp = Number.isFinite(decayExp) ? decayExp : 2.5;

  const start = Math.max(0, rawOff);
  const n = Math.max(0, Math.min(512, rawCnt));
  const total = Math.max(1, rawTot);
  const exp = Math.max(0.1, Math.min(10, rawExp));

  let s = (rawSeed ^ Math.imul(start + 1, 0x9e3779b1)) >>> 0;
  const out = new Float64Array(n);
  for (let i = 0; i < n; i++) {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    const rnd = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    const idx = Math.min(start + i, total);
    const decay = Math.pow(1 - idx / total, exp);
    out[i] = (rnd * 2 - 1) * decay;
  }
  return out;
}
