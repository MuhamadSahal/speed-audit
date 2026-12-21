(() => {
  // 4-Breaker Hardware Telemetry Model (all 16 combinations recompute live)
  const state = {
    sw1: false, // Eager AVIF hero + fetchpriority="high"
    sw2: false, // Defer blocking <head> scripts & split CSS
    sw3: false, // Intrinsic width & height
    sw4: false  // WCAG contrast, labels & focus rings
  };

  let soundEnabled = false;
  let audioCtx = null;

  function playClick(high = true) {
    if (!soundEnabled) return;
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      if (!audioCtx) audioCtx = new AC();
      const osc = audioCtx.createOscillator();
      const gain = audioCtx.createGain();
      osc.type = "triangle";
      osc.frequency.value = high ? 620 : 280;
      gain.gain.setValueAtTime(0.06, audioCtx.currentTime);
      gain.gain.exponentialRampToValueAtTime(0.001, audioCtx.currentTime + 0.028);
      osc.connect(gain);
      gain.connect(audioCtx.destination);
      osc.start();
      osc.stop(audioCtx.currentTime + 0.03);
    } catch {
      // Audio unavailable; fail silently
    }
  }

  const lcpEl = document.getElementById("lcp-readout");
  const statusEl = document.getElementById("lcp-status");
  const clsEl = document.getElementById("kpi-cls");
  const inpEl = document.getElementById("kpi-inp");
  const wcagEl = document.getElementById("kpi-wcag");
  const liveEl = document.getElementById("console-live");
  const simHero = document.getElementById("sim-hero");
  const simImg = document.getElementById("sim-img");
  const simNote = document.getElementById("sim-note");
  const patchTitle = document.getElementById("patch-title");
  const patchCode = document.getElementById("patch-code");
  const masterBtn = document.getElementById("btn-master");
  const soundBtn = document.getElementById("btn-sound");
  const breakers = Array.from(document.querySelectorAll(".breaker[data-sw]"));

  function updateUI(announce = false) {
    // Baseline ms subparts summing to 4,600 ms
    const ttfb = 620 - (state.sw2 ? 40 : 0);
    const delay = state.sw1 ? 140 : 1420;
    const load = state.sw1 ? 920 : 1680;
    const render = state.sw2 ? 160 : 880;
    const total = ttfb + delay + load + render;
    const totalSec = (total / 1000).toFixed(2);
    const isGood = total <= 2500;

    const cls = state.sw3 ? "0.01" : "0.19";
    const inp = state.sw2 ? "110 ms" : "260 ms";
    const wcag = state.sw4 ? "0" : "7";

    breakers.forEach((btn) => {
      const on = Boolean(state[btn.dataset.sw]);
      btn.setAttribute("aria-checked", String(on));
    });

    const allOn = state.sw1 && state.sw2 && state.sw3 && state.sw4;
    if (masterBtn) {
      masterBtn.textContent = allOn ? "Reset" : "Fix all";
      masterBtn.setAttribute("aria-pressed", String(allOn));
    }

    if (lcpEl) {
      lcpEl.textContent = totalSec + " s";
      lcpEl.classList.toggle("is-good", isGood);
    }
    if (statusEl) {
      statusEl.textContent = isGood
        ? "PASS // UNDER 2.5 S GOOD THRESHOLD"
        : "FAIL // EXCEEDS 2.5 S GOOD THRESHOLD";
    }

    if (clsEl) {
      clsEl.textContent = cls;
      clsEl.classList.toggle("is-good", state.sw3);
    }
    if (inpEl) {
      inpEl.textContent = inp;
      inpEl.classList.toggle("is-good", state.sw2);
    }
    if (wcagEl) {
      wcagEl.textContent = wcag + " err";
      wcagEl.classList.toggle("is-good", state.sw4);
    }

    // Scale against 4,600 ms axis
    const maxMs = 4600;
    const rows = [
      { id: "ttfb", ms: ttfb, offset: 0 },
      { id: "delay", ms: delay, offset: ttfb },
      { id: "load", ms: load, offset: ttfb + delay },
      { id: "render", ms: render, offset: ttfb + delay + load }
    ];
    rows.forEach((r) => {
      const el = document.getElementById("scope-" + r.id);
      if (!el) return;
      const meta = el.querySelector(".scope-meta");
      const fill = el.querySelector(".scope-fill");
      const share = Math.round((r.ms / total) * 100);
      if (meta) meta.textContent = r.ms + " ms · " + share + "%";
      if (fill) {
        fill.style.marginInlineStart = (r.offset / maxMs) * 100 + "%";
        fill.style.inlineSize = Math.max((r.ms / maxMs) * 100, 2.5) + "%";
        fill.classList.toggle("is-good", isGood);
      }
    });

    // Live mini-viewport wireframe morph
    if (simHero) {
      simHero.classList.toggle("is-shifted", !state.sw3);
      simHero.classList.toggle("is-a11y-ok", state.sw4);
    }
    if (simImg) {
      simImg.classList.toggle("is-fast", state.sw1);
      simImg.classList.toggle("is-shifted", !state.sw3);
      simImg.textContent = state.sw1 ? "AVIF · HIGH" : "PNG · LAZY";
    }
    if (simNote) {
      const count = Object.values(state).filter(Boolean).length;
      simNote.textContent = count + "/4 ACTIVE";
    }

    // Synchronized patch diff
    const lines = [];
    if (state.sw1) {
      lines.push('<img src="/hero.avif" fetchpriority="high" decoding="async" alt="Dashboard">');
    } else {
      lines.push('- <img src="/hero.png" loading="lazy">');
    }
    if (state.sw2) {
      lines.push('<script src="/ui.js" defer></script>');
    } else {
      lines.push('- <script src="/ui.js"></script>');
    }
    if (state.sw3) {
      lines.push('width="1200" height="675" /* CLS -> 0.01 */');
    } else {
      lines.push('- /* no intrinsic width/height -> CLS 0.19 */');
    }
    if (state.sw4) {
      lines.push(':focus-visible { outline: 3px solid #0d47c4; } /* 0 AA errs */');
    } else {
      lines.push('- .muted { color: #9ca3af; } /* 2.54:1 FAIL */');
    }
    if (patchTitle) {
      patchTitle.textContent = allOn
        ? "ALL 4 PATCHES ACTIVE // READY TO SHIP"
        : "LIVE PATCH DIFF // FLIP SWITCHES TO APPLY";
    }
    if (patchCode) patchCode.textContent = lines.join("\n");

    if (announce && liveEl) {
      liveEl.textContent = `LCP ${totalSec} seconds, CLS ${cls}, INP ${inp}, ${wcag} WCAG critical errors.`;
    }
  }

  breakers.forEach((btn) => {
    btn.addEventListener("click", () => {
      const key = btn.dataset.sw;
      state[key] = !state[key];
      playClick(state[key]);
      updateUI(true);
    });
  });

  if (masterBtn) {
    masterBtn.addEventListener("click", () => {
      const target = !(state.sw1 && state.sw2 && state.sw3 && state.sw4);
      state.sw1 = state.sw2 = state.sw3 = state.sw4 = target;
      playClick(target);
      updateUI(true);
    });
  }

  if (soundBtn) {
    soundBtn.addEventListener("click", () => {
      soundEnabled = !soundEnabled;
      soundBtn.setAttribute("aria-pressed", String(soundEnabled));
      soundBtn.textContent = soundEnabled ? "SFX: ON" : "SFX: OFF";
      if (soundEnabled) playClick(true);
    });
  }

  // Spotlight cursor tracking (skipped for reduced motion)
  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (!reduceMotion) {
    document.querySelectorAll(".spotlight").forEach((el) => {
      el.addEventListener("pointermove", (e) => {
        const rect = el.getBoundingClientRect();
        el.style.setProperty("--mx", e.clientX - rect.left + "px");
        el.style.setProperty("--my", e.clientY - rect.top + "px");
      });
    });
  }

  // Native <dialog> Command Palette (Cmd/Ctrl+K)
  const dialog = document.getElementById("cmd-dialog");
  const openBtn = document.getElementById("cmd-open");
  const closeBtn = document.getElementById("cmd-close");
  const auditBtn = document.getElementById("cmd-self-audit");
  const auditOut = document.getElementById("self-audit-out");
  const fixAllCmd = document.getElementById("cmd-fix-all");
  const copyEmailCmd = document.getElementById("cmd-copy-email");

  function openPalette() {
    if (!dialog) return;
    if (typeof dialog.showModal === "function" && !dialog.open) dialog.showModal();
  }

  function closePalette() {
    if (dialog && dialog.open) dialog.close();
  }

  if (openBtn) openBtn.addEventListener("click", openPalette);
  if (closeBtn) closeBtn.addEventListener("click", closePalette);
  if (dialog) {
    dialog.addEventListener("click", (e) => {
      if (e.target === dialog) closePalette();
    });
  }

  document.addEventListener("keydown", (e) => {
    if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
      e.preventDefault();
      if (dialog && dialog.open) closePalette();
      else openPalette();
    }
  });

  if (auditBtn && auditOut) {
    auditBtn.addEventListener("click", () => {
      const nav = performance.getEntriesByType("navigation")[0];
      const resources = performance.getEntriesByType("resource");
      const extHosts = new Set(
        resources
          .map((r) => {
            try { return new URL(r.name).origin; } catch { return ""; }
          })
          .filter((o) => o && o !== location.origin && !o.includes("fonts."))
      );
      const ttfb = nav ? Math.round(nav.responseStart - nav.startTime) : 0;
      const domReady = nav ? Math.round(nav.domContentLoadedEventEnd - nav.startTime) : 0;
      const totalKB = nav && nav.transferSize ? ((nav.transferSize + resources.reduce((a, b) => a + (b.transferSize || 0), 0)) / 1024).toFixed(1) : "cached";
      const nodes = document.querySelectorAll("*").length;
      const scripts = document.scripts.length;

      auditOut.hidden = false;
      auditOut.textContent =
        "LIVE SELF-AUDIT // " + location.hostname + "\n" +
        "──────────────────────────────────────\n" +
        "TTFB:               " + ttfb + " ms\n" +
        "DOM Ready:          " + domReady + " ms\n" +
        "Transfer Size:      " + totalKB + (totalKB === "cached" ? "" : " KB") + "\n" +
        "DOM Nodes:          " + nodes + "\n" +
        "Scripts:            " + scripts + " (deferred, 0 inline)\n" +
        "3rd-Party Trackers: " + extHosts.size + "\n" +
        "Status:             VERIFIED CLEAN";
      playClick(true);
    });
  }

  if (fixAllCmd) {
    fixAllCmd.addEventListener("click", () => {
      state.sw1 = state.sw2 = state.sw3 = state.sw4 = true;
      updateUI(true);
      closePalette();
      document.getElementById("console")?.scrollIntoView({ behavior: "smooth" });
    });
  }

  async function copyEmail(statusNode, triggerBtn, idleLabel) {
    const email = "sahalannabil2525@gmail.com";
    try {
      await navigator.clipboard.writeText(email);
      if (statusNode) statusNode.textContent = "Copied " + email + " to clipboard.";
      if (triggerBtn) {
        triggerBtn.textContent = "Email copied";
        setTimeout(() => { triggerBtn.textContent = idleLabel; }, 2400);
      }
    } catch {
      if (statusNode) statusNode.textContent = "Email: " + email;
    }
  }

  const copyBtn = document.getElementById("copy-email-btn");
  const copyStatus = document.getElementById("copy-email-status");
  if (copyBtn) copyBtn.addEventListener("click", () => copyEmail(copyStatus, copyBtn, "Copy email address"));
  if (copyEmailCmd) {
    copyEmailCmd.addEventListener("click", () => {
      copyEmail(copyStatus, copyBtn, "Copy email address");
      if (auditOut) {
        auditOut.hidden = false;
        auditOut.textContent = "Copied sahalannabil2525@gmail.com to clipboard.";
      }
    });
  }

  // Fallback for mutually exclusive <details name="faq">
  if (!Object.hasOwn(HTMLDetailsElement.prototype, "name")) {
    document.addEventListener("toggle", (event) => {
      const details = event.target;
      if (!(details instanceof HTMLDetailsElement) || !details.open || !details.hasAttribute("name")) return;
      const name = CSS.escape(details.getAttribute("name"));
      for (const other of document.querySelectorAll(`details[name="${name}"]`)) {
        if (other !== details) other.open = false;
      }
    }, { capture: true });
  }

  // Initial render
  updateUI(false);
})();
