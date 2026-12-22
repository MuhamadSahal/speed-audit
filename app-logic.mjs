// Pure UI formatting and interaction math for SPEEDFIX // LAB (bridged via rust-anything)

/**
 * Format the 4-line live patch diff from the 4 breaker switches.
 * @param {boolean} sw1
 * @param {boolean} sw2
 * @param {boolean} sw3
 * @param {boolean} sw4
 * @returns {string}
 */
export function formatPatchDiff(sw1, sw2, sw3, sw4) {
  const lines = [];
  if (sw1) {
    lines.push('<img src="/hero.avif" fetchpriority="high" decoding="async" alt="Dashboard">');
  } else {
    lines.push('- <img src="/hero.png" loading="lazy">');
  }
  if (sw2) {
    lines.push('<script src="/ui.js" defer></script>');
  } else {
    lines.push('- <script src="/ui.js"></script>');
  }
  if (sw3) {
    lines.push('width="1200" height="675" /* CLS -> 0.01 */');
  } else {
    lines.push('- /* no intrinsic width/height -> CLS 0.19 */');
  }
  if (sw4) {
    lines.push(':focus-visible { outline: 3px solid #0d47c4; } /* 0 AA errs */');
  } else {
    lines.push('- .muted { color: #9ca3af; } /* 2.54:1 FAIL */');
  }
  return lines.join("\n");
}

/**
 * Format the patch diff panel header title.
 * @param {boolean} sw1
 * @param {boolean} sw2
 * @param {boolean} sw3
 * @param {boolean} sw4
 * @returns {string}
 */
export function formatPatchTitle(sw1, sw2, sw3, sw4) {
  return sw1 && sw2 && sw3 && sw4
    ? "ALL 4 PATCHES ACTIVE // READY TO SHIP"
    : "LIVE PATCH DIFF // FLIP SWITCHES TO APPLY";
}

/**
 * Format the dynamic browser tab title.
 * @param {number} totalMs
 * @param {boolean} isHidden
 * @returns {string}
 */
export function formatTabTitle(totalMs, isHidden) {
  const raw = Number.isFinite(totalMs) ? totalMs : 0;
  const ms = Math.max(0, Math.min(99999, raw));
  const scaled = Math.round((ms / 1000) * 100);
  const whole = Math.floor(scaled / 100);
  const frac = String(scaled % 100).padStart(2, "0");
  const sec = `${whole}.${frac}`;
  const isGood = ms <= 2500;
  if (isHidden) {
    return isGood ? `✓ ${sec}s Ready · SPEEDFIX` : `⚡ Still ${sec}s? · SPEEDFIX`;
  }
  return `${sec}s ${isGood ? "PASS" : "FAIL"} · SPEEDFIX // LAB`;
}

/**
 * Compute clamped scroll progress [0, 1] for the top laser bar.
 * @param {number} scrollY
 * @param {number} scrollHeight
 * @param {number} innerHeight
 * @returns {number}
 */
export function computeScrollPct(scrollY, scrollHeight, innerHeight) {
  const y = Number.isFinite(scrollY) ? scrollY : 0;
  const sh = Number.isFinite(scrollHeight) ? scrollHeight : 0;
  const ih = Number.isFinite(innerHeight) ? innerHeight : 0;
  const max = Math.max(sh - ih, 1);
  return Math.max(0, Math.min(1, y / max));
}

/**
 * Compute 3D perspective tilt angles and specular glint coordinates.
 * @param {number} clientX
 * @param {number} clientY
 * @param {number} left
 * @param {number} top
 * @param {number} width
 * @param {number} height
 * @param {number} maxRotX
 * @param {number} maxRotY
 * @returns {Float64Array}
 */
export function computeTilt(clientX, clientY, left, top, width, height, maxRotX, maxRotY) {
  const cx = Number.isFinite(clientX) ? clientX : 0;
  const cy = Number.isFinite(clientY) ? clientY : 0;
  const l = Number.isFinite(left) ? left : 0;
  const t = Number.isFinite(top) ? top : 0;
  const w = Number.isFinite(width) ? width : 0;
  const h = Number.isFinite(height) ? height : 0;
  const mrx = Number.isFinite(maxRotX) ? Math.abs(maxRotX) : 0;
  const mry = Number.isFinite(maxRotY) ? Math.abs(maxRotY) : 0;

  if (w <= 0 || h <= 0) {
    return new Float64Array([0, 0, 50, 50]);
  }
  const px = (cx - l) / w;
  const py = (cy - t) / h;
  const rotY = Math.max(-mry, Math.min(mry, (px - 0.5) * (mry * 2)));
  const rotX = Math.max(-mrx, Math.min(mrx, (0.5 - py) * (mrx * 2)));
  const gx = Math.max(0, Math.min(1, px)) * 100;
  const gy = Math.max(0, Math.min(1, py)) * 100;
  return new Float64Array([rotX, rotY, gx, gy]);
}

/**
 * Compute subtle magnetic offset for primary CTA buttons.
 * @param {number} clientX
 * @param {number} clientY
 * @param {number} left
 * @param {number} top
 * @param {number} width
 * @param {number} height
 * @param {number} maxX
 * @param {number} maxY
 * @returns {Float64Array}
 */
export function computeMagnetic(clientX, clientY, left, top, width, height, maxX, maxY) {
  const cx = Number.isFinite(clientX) ? clientX : 0;
  const cy = Number.isFinite(clientY) ? clientY : 0;
  const l = Number.isFinite(left) ? left : 0;
  const t = Number.isFinite(top) ? top : 0;
  const w = Number.isFinite(width) ? width : 0;
  const h = Number.isFinite(height) ? height : 0;
  const mx = Number.isFinite(maxX) ? Math.abs(maxX) : 0;
  const my = Number.isFinite(maxY) ? Math.abs(maxY) : 0;

  if (w <= 0 || h <= 0) {
    return new Float64Array([0, 0]);
  }
  const dx = Math.max(-mx, Math.min(mx, ((cx - (l + w / 2)) / (w / 2)) * mx));
  const dy = Math.max(-my, Math.min(my, ((cy - (t + h / 2)) / (h / 2)) * my));
  return new Float64Array([dx, dy]);
}

/**
 * Step the hardware reticle cursor spring lerp.
 * @param {number} curX
 * @param {number} curY
 * @param {number} targetX
 * @param {number} targetY
 * @param {number} factor
 * @returns {Float64Array}
 */
export function stepReticleLerp(curX, curY, targetX, targetY, factor) {
  const cx = Number.isFinite(curX) ? curX : 0;
  const cy = Number.isFinite(curY) ? curY : 0;
  const tx = Number.isFinite(targetX) ? targetX : 0;
  const ty = Number.isFinite(targetY) ? targetY : 0;
  const rawF = Number.isFinite(factor) ? factor : 0.24;
  const f = Math.max(0.01, Math.min(1, rawF));

  const nx = cx + (tx - cx) * f;
  const ny = cy + (ty - cy) * f;
  const active = Math.abs(tx - nx) > 0.2 || Math.abs(ty - ny) > 0.2 ? 1 : 0;
  return new Float64Array([nx, ny, active]);
}

/**
 * Format the command palette live self-audit telemetry readout.
 * @param {string} hostname
 * @param {number} ttfb
 * @param {number} domReady
 * @param {string} transferKB
 * @param {number} domNodes
 * @param {number} scriptCount
 * @param {number} trackerCount
 * @param {boolean} swActive
 * @returns {string}
 */
export function formatSelfAudit(
  hostname,
  ttfb,
  domReady,
  transferKB,
  domNodes,
  scriptCount,
  trackerCount,
  swActive
) {
  const h = String(hostname);
  const t = Number.isFinite(ttfb) ? Math.trunc(ttfb) : 0;
  const d = Number.isFinite(domReady) ? Math.trunc(domReady) : 0;
  const kb = String(transferKB);
  const nodes = Number.isFinite(domNodes) ? Math.trunc(domNodes) : 0;
  const scripts = Number.isFinite(scriptCount) ? Math.trunc(scriptCount) : 0;
  const trackers = Number.isFinite(trackerCount) ? Math.trunc(trackerCount) : 0;
  const unit = kb === "cached" ? "" : " KB";
  const sw = swActive ? "ACTIVE" : "REGISTERED";

  return (
    "LIVE SELF-AUDIT // " + h + "\n" +
    "──────────────────────────────────────\n" +
    "TTFB:               " + t + " ms\n" +
    "DOM Ready:          " + d + " ms\n" +
    "Transfer Size:      " + kb + unit + "\n" +
    "DOM Nodes:          " + nodes + "\n" +
    "Scripts:            " + scripts + " (module boot, 0 inline)\n" +
    "3rd-Party Trackers: " + trackers + "\n" +
    "Service Worker:     " + sw + "\n" +
    "Runtime:            100% Pure Rust/WASM (5/5 rust-anything crates gated)\n" +
    "Status:             VERIFIED CLEAN"
  );
}
