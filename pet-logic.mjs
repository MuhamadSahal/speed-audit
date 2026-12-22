// Pure physics, navigation, and dialogue logic for BYTE the pixel pup (bridged via rust-anything)

/**
 * Clamp BYTE's horizontal position inside the viewport track.
 * @param {number} val
 * @param {number} innerWidth
 * @param {number} petW
 * @returns {number}
 */
export function clampPetX(val, innerWidth, petW) {
  const v = Number.isFinite(val) ? val : 0;
  const iw = Number.isFinite(innerWidth) ? innerWidth : 0;
  const pw = Number.isFinite(petW) ? petW : 0;
  const hi = iw - pw - 8;
  return Math.max(8, Math.min(hi, v));
}

/**
 * Compute follow target position and side offset relative to the cursor.
 * @param {number} cursorX
 * @param {number} petX
 * @param {number} innerWidth
 * @param {number} petW
 * @returns {Float64Array}
 */
export function computeFollowTarget(cursorX, petX, innerWidth, petW) {
  const cx = Number.isFinite(cursorX) ? cursorX : 0;
  const px = Number.isFinite(petX) ? petX : 0;
  const iw = Number.isFinite(innerWidth) ? innerWidth : 0;
  const pw = Number.isFinite(petW) ? petW : 0;
  const side = cx > px + pw / 2 ? 1 : -1;
  const target = clampPetX(cx - side * 64, iw, pw);
  return new Float64Array([target, side]);
}

/**
 * Step BYTE horizontally toward targetX.
 * @param {number} x
 * @param {number} targetX
 * @param {boolean} ballFetching
 * @returns {Float64Array}
 */
export function stepPetMove(x, targetX, ballFetching) {
  const curX = Number.isFinite(x) ? x : 0;
  const tx = Number.isFinite(targetX) ? targetX : 0;
  const dist = tx - curX;
  const abs = Math.abs(dist);
  const facing = dist < 0 ? 180 : 0;

  if (abs <= 2) {
    return new Float64Array([tx, facing, 1, 0]);
  }
  const running = abs > 260 || Boolean(ballFetching);
  const speed = running ? 5.5 : 2.2;
  const step = Math.min(speed, abs);
  const nextX = dist < 0 ? curX - step : curX + step;
  return new Float64Array([nextX, facing, 0, running ? 1 : 0]);
}

/**
 * Compute arrival drop-in hop height over 520ms with rebound bounce.
 * @param {number} elapsedMs
 * @returns {Float64Array}
 */
export function stepArrivalDrop(elapsedMs) {
  const e = Number.isFinite(elapsedMs) ? elapsedMs : 0;
  const p = Math.max(0, Math.min(1, e / 520));
  if (p >= 1) {
    return new Float64Array([0, 1]);
  }
  let hop = 0;
  if (p < 0.68) {
    const k = p / 0.68;
    hop = (1 - k * k) * 120;
  } else {
    const k = (p - 0.68) / 0.32;
    hop = Math.sin(k * Math.PI) * 16;
  }
  return new Float64Array([hop, 0]);
}

/**
 * Compute a sinusoidal hop arc.
 * @param {number} elapsedMs
 * @param {number} durationMs
 * @param {number} height
 * @returns {Float64Array}
 */
export function stepHopArc(elapsedMs, durationMs, height) {
  const e = Number.isFinite(elapsedMs) ? elapsedMs : 0;
  const d = Number.isFinite(durationMs) ? durationMs : 0;
  const h = Number.isFinite(height) ? height : 0;
  if (d <= 0) {
    return new Float64Array([0, 1]);
  }
  const p = Math.max(0, Math.min(1, e / d));
  if (p >= 1) {
    return new Float64Array([0, 1]);
  }
  return new Float64Array([Math.sin(p * Math.PI) * h, 0]);
}

/**
 * Compute floor shadow scaleX and opacity from total height off floor.
 * @param {number} totalLift
 * @returns {Float64Array}
 */
export function computeShadow(totalLift) {
  const l = Number.isFinite(totalLift) ? totalLift : 0;
  const sx = Math.max(0.28, Math.min(1, 1 - l / 420));
  const op = Math.max(0.18, Math.min(1, 1 - l / 520));
  return new Float64Array([sx, op]);
}

/**
 * Step the fetch ball projectile physics by one frame.
 * @param {number} ballX
 * @param {number} ballY
 * @param {number} vx
 * @param {number} vy
 * @param {number} bounces
 * @param {number} innerWidth
 * @param {number} gravity
 * @returns {Float64Array}
 */
export function stepBallProjectile(ballX, ballY, vx, vy, bounces, innerWidth, gravity) {
  const bx = Number.isFinite(ballX) ? ballX : 0;
  const by = Number.isFinite(ballY) ? ballY : 0;
  let nvx = Number.isFinite(vx) ? vx : 0;
  let nvy = Number.isFinite(vy) ? vy : 0;
  let nb = Number.isFinite(bounces) ? Math.trunc(bounces) : 0;
  const iw = Number.isFinite(innerWidth) ? innerWidth : 0;
  const g = Number.isFinite(gravity) ? gravity : 0;

  const maxX = Math.max(10, iw - 24);
  const nx = Math.max(10, Math.min(maxX, bx + nvx));
  let ny = by + nvy;
  nvy += g;
  let bounced = 0;
  let done = 0;

  if (ny >= 0) {
    ny = 0;
    if (nb < 2) {
      nb += 1;
      nvy = -Math.abs(nvy) * 0.45;
      nvx *= 0.72;
      bounced = 1;
    } else {
      nvy = 0;
      nvx = 0;
      done = 1;
    }
  }

  return new Float64Array([nx, ny, nvx, nvy, nb, bounced, done]);
}

/**
 * Compute BYTE's lift, smoothed drag velocity, and dangle angle while held.
 * @param {number} clientY
 * @param {number} innerHeight
 * @param {number} petW
 * @param {number} prevDragVx
 * @param {number} dx
 * @returns {Float64Array}
 */
export function computeHeldPose(clientY, innerHeight, petW, prevDragVx, dx) {
  const cy = Number.isFinite(clientY) ? clientY : 0;
  const ih = Number.isFinite(innerHeight) ? innerHeight : 0;
  const pw = Number.isFinite(petW) ? petW : 0;
  const pvx = Number.isFinite(prevDragVx) ? prevDragVx : 0;
  const d = Number.isFinite(dx) ? dx : 0;

  const maxLift = Math.max(28, ih - pw - 24);
  const lift = Math.max(28, Math.min(maxLift, ih - 12 - pw / 2 - cy));
  const nextDragVx = pvx * 0.55 + d * 0.45;
  const dangle = Math.max(-22, Math.min(22, -nextDragVx * 1.6));
  return new Float64Array([lift, nextDragVx, dangle]);
}

/**
 * Pick a cute speech bubble line for BYTE by category and index.
 * @param {number} category
 * @param {number} index
 * @returns {string}
 */
export function pickPetLine(category, index) {
  const cat = Number.isFinite(category) ? Math.trunc(category) : 0;
  const idx = Number.isFinite(index) ? Math.trunc(index) : 0;

  if (cat === 0) {
    const lines = [
      "yip! ♥",
      "again! again!",
      "*wags tail*",
      "1.80s or bust!",
      "you're my favorite human",
      "*happy zoomies*"
    ];
    return lines[((idx % 6) + 6) % 6];
  }
  if (cat === 1) {
    const lines = [
      "wheee!! ♥",
      "up up up! ♪",
      "i'm flying!!",
      "hold me forever ♥",
      "*happy dangling*"
    ];
    return lines[((idx % 5) + 5) % 5];
  }
  if (cat === 2) {
    const lines = ["whoaaa!!", "incoming!!", "geronimo!!"];
    return lines[((idx % 3) + 3) % 3];
  }
  if (cat === 3) {
    const lines = [
      "oof! nailed it",
      "10/10 landing!",
      "*dusts off paws*",
      "again! drop me again!"
    ];
    return lines[((idx % 4) + 4) % 4];
  }
  if (cat === 4) {
    return `${idx} pets! best day ever`;
  }
  return `fetch #${idx}! again?`;
}
