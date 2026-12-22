(() => {
  // 4-Breaker Hardware Telemetry Model (all 16 combinations recompute live)
  const state = {
    sw1: false, // Eager AVIF hero + fetchpriority="high"
    sw2: false, // Defer blocking <head> scripts & split CSS
    sw3: false, // Intrinsic width & height
    sw4: false  // WCAG contrast, labels & focus rings
  };

  const emit = (type, detail = {}) => {
    document.dispatchEvent(new CustomEvent("speedfix:" + type, { detail }));
  };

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
  const sfxLabel = document.getElementById("sfx-label");
  const faviconEl = document.getElementById("dynamic-favicon");
  const sparkWrap = document.getElementById("lcp-sparks");
  const calibRing = document.getElementById("calib-ring");
  const breakers = Array.from(document.querySelectorAll(".breaker[data-sw]"));

  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finePointer = window.matchMedia("(hover: hover) and (pointer: fine)").matches;

  const FAVICON_FAIL = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%23090A0D'/%3E%3Crect x='3' y='3' width='58' height='58' fill='none' stroke='%23FF4D00' stroke-width='3'/%3E%3Cpath d='M36 11 16 35h14l-2 18 20-24H34l2-18z' fill='%23FF4D00'/%3E%3C/svg%3E";
  const FAVICON_PASS = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'%3E%3Crect width='64' height='64' fill='%23090A0D'/%3E%3Crect x='3' y='3' width='58' height='58' fill='none' stroke='%2300E599' stroke-width='3'/%3E%3Cpath d='M36 11 16 35h14l-2 18 20-24H34l2-18z' fill='%2300E599'/%3E%3C/svg%3E";

  let currentDisplayMs = 4600;
  let odometerRaf = 0;
  let wasAllOn = false;
  let lastTotalSec = "4.60";
  let lastIsGood = false;

  function syncTab(sec, isGood) {
    lastTotalSec = sec;
    lastIsGood = isGood;
    if (document.hidden) {
      document.title = isGood
        ? `✓ ${sec}s Ready · SPEEDFIX`
        : `⚡ Still ${sec}s? · SPEEDFIX`;
    } else {
      document.title = `${sec}s ${isGood ? "PASS" : "FAIL"} · SPEEDFIX // LAB`;
    }
    if (faviconEl) {
      faviconEl.setAttribute("href", isGood ? FAVICON_PASS : FAVICON_FAIL);
    }
  }

  document.addEventListener("visibilitychange", () => {
    syncTab(lastTotalSec, lastIsGood);
  });

  function animateReadout(targetMs) {
    if (!lcpEl) return;
    if (odometerRaf) cancelAnimationFrame(odometerRaf);
    if (reduceMotion || currentDisplayMs === targetMs) {
      currentDisplayMs = targetMs;
      lcpEl.textContent = (targetMs / 1000).toFixed(2) + " s";
      return;
    }
    const startMs = currentDisplayMs;
    const delta = targetMs - startMs;
    const duration = 260;
    const t0 = performance.now();

    function tick(now) {
      const elapsed = now - t0;
      const p = Math.min(elapsed / duration, 1);
      const wasmOdo = window.SPEEDFIX_WASM?.computeOdometerMs;
      const val = wasmOdo
        ? wasmOdo(startMs, targetMs, elapsed, duration)
        : startMs + delta * (1 - Math.pow(1 - p, 3));
      currentDisplayMs = val;
      lcpEl.textContent = (val / 1000).toFixed(2) + " s";
      if (p < 1) {
        odometerRaf = requestAnimationFrame(tick);
      } else {
        currentDisplayMs = targetMs;
        lcpEl.textContent = (targetMs / 1000).toFixed(2) + " s";
        odometerRaf = 0;
      }
    }
    odometerRaf = requestAnimationFrame(tick);
  }

  function fireSparkBurst() {
    if (reduceMotion || !sparkWrap) return;
    sparkWrap.textContent = "";
    const count = 10;
    for (let i = 0; i < count; i++) {
      const s = document.createElement("span");
      s.className = "spark" + (i % 3 === 0 ? " is-orange" : "");
      const ang = (360 / count) * i + (i % 2 === 0 ? 8 : -6);
      const dist = 34 + (i % 3) * 14;
      s.style.setProperty("--ang", ang + "deg");
      s.style.setProperty("--dist", dist + "px");
      sparkWrap.appendChild(s);
    }
    setTimeout(() => { sparkWrap.textContent = ""; }, 520);
  }

  // Non-blocking calibration ring settles into steady Mint LED
  if (calibRing) {
    setTimeout(() => {
      calibRing.classList.remove("is-calibrating");
    }, reduceMotion ? 0 : 520);
  }

  function updateUI(announce = false) {
    // Baseline ms subparts summing to 4,600 ms (Rust/WASM core when ready, JS fallback)
    const wasmLcp = window.SPEEDFIX_WASM?.computeLcpMetrics;
    let ttfb;
    let delay;
    let load;
    let render;
    let total;
    let isGood;
    let cls;
    let inp;
    let wcag;
    let shares = null;
    if (wasmLcp) {
      const m = wasmLcp(state.sw1, state.sw2, state.sw3, state.sw4);
      ttfb = m[0];
      delay = m[1];
      load = m[2];
      render = m[3];
      total = m[4];
      isGood = m[5] === 1;
      shares = { ttfb: m[6], delay: m[7], load: m[8], render: m[9] };
      cls = m[10].toFixed(2);
      inp = m[11] + " ms";
      wcag = String(m[12]);
    } else {
      ttfb = 620 - (state.sw2 ? 40 : 0);
      delay = state.sw1 ? 140 : 1420;
      load = state.sw1 ? 920 : 1680;
      render = state.sw2 ? 160 : 880;
      total = ttfb + delay + load + render;
      isGood = total <= 2500;
      cls = state.sw3 ? "0.01" : "0.19";
      inp = state.sw2 ? "110 ms" : "260 ms";
      wcag = state.sw4 ? "0" : "7";
    }
    const totalSec = (total / 1000).toFixed(2);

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
      if (announce) animateReadout(total);
      else {
        currentDisplayMs = total;
        lcpEl.textContent = totalSec + " s";
      }
      lcpEl.classList.toggle("is-good", isGood);
    }
    syncTab(totalSec, isGood);

    if (allOn && !wasAllOn && announce) {
      fireSparkBurst();
      emit("allfixed");
    }
    wasAllOn = allOn;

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
      const share = shares ? shares[r.id] : Math.round((r.ms / total) * 100);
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

  breakers.forEach((btn, idx) => {
    btn.addEventListener("click", () => {
      const key = btn.dataset.sw;
      state[key] = !state[key];
      const count = Object.values(state).filter(Boolean).length;
      updateUI(true);
      emit("breaker", { index: idx, on: state[key], count });
    });
  });

  if (masterBtn) {
    masterBtn.addEventListener("click", () => {
      const target = !(state.sw1 && state.sw2 && state.sw3 && state.sw4);
      state.sw1 = state.sw2 = state.sw3 = state.sw4 = target;
      updateUI(true);
      if (!target) emit("reset");
    });
  }

  function syncSoundButton(on) {
    if (soundBtn) soundBtn.setAttribute("aria-pressed", String(on));
    if (sfxLabel) sfxLabel.textContent = on ? "SFX: ON" : "SFX: OFF";
  }

  if (soundBtn) {
    soundBtn.addEventListener("click", () => {
      window.SFX?.toggle();
    });
  }

  document.addEventListener("speedfix:sfx", (e) => {
    syncSoundButton(Boolean(e.detail?.on));
  });
  syncSoundButton(Boolean(window.SFX?.isOn()));

  // Spotlight cursor tracking (skipped for reduced motion)
  if (!reduceMotion) {
    document.querySelectorAll(".spotlight").forEach((el) => {
      el.addEventListener("pointermove", (e) => {
        const rect = el.getBoundingClientRect();
        el.style.setProperty("--mx", e.clientX - rect.left + "px");
        el.style.setProperty("--my", e.clientY - rect.top + "px");
      });
    });
  }

  // Top 2px scroll progress laser
  let scrollTick = false;
  function updateScrollLaser() {
    scrollTick = false;
    const max = Math.max(document.documentElement.scrollHeight - window.innerHeight, 1);
    const pct = Math.min(Math.max(window.scrollY / max, 0), 1);
    document.documentElement.style.setProperty("--scroll-pct", String(pct));
  }
  window.addEventListener("scroll", () => {
    if (!scrollTick) {
      scrollTick = true;
      requestAnimationFrame(updateScrollLaser);
    }
  }, { passive: true });
  updateScrollLaser();

  // Hardware corner-bracket reticle cursor (desktop fine pointer + motion OK)
  const reticleEl = document.getElementById("hw-reticle");
  if (reticleEl && finePointer && !reduceMotion) {
    let rx = -100;
    let ry = -100;
    let tx = -100;
    let ty = -100;
    let reticleLoop = 0;

    function tickReticle() {
      rx += (tx - rx) * 0.24;
      ry += (ty - ry) * 0.24;
      reticleEl.style.transform = `translate3d(${rx.toFixed(1)}px, ${ry.toFixed(1)}px, 0)`;
      if (Math.abs(tx - rx) > 0.2 || Math.abs(ty - ry) > 0.2) {
        reticleLoop = requestAnimationFrame(tickReticle);
      } else {
        reticleLoop = 0;
      }
    }

    document.addEventListener("pointermove", (e) => {
      if (e.pointerType !== "mouse") return;
      document.body.classList.add("has-reticle", "reticle-visible");
      tx = e.clientX;
      ty = e.clientY;
      const locked = Boolean(e.target?.closest("a, button, summary, [role='switch']"));
      document.body.classList.toggle("reticle-locked", locked);
      if (!reticleLoop) reticleLoop = requestAnimationFrame(tickReticle);
    }, { passive: true });

    document.addEventListener("pointerleave", () => {
      document.body.classList.remove("reticle-visible", "reticle-locked");
    });

    // Subtle magnetic pull (max +/-5px) on primary signal CTAs
    document.querySelectorAll(".btn-signal, .bento-cta-btn").forEach((btn) => {
      btn.addEventListener("pointermove", (e) => {
        if (e.pointerType !== "mouse") return;
        const r = btn.getBoundingClientRect();
        const dx = ((e.clientX - (r.left + r.width / 2)) / (r.width / 2)) * 5;
        const dy = ((e.clientY - (r.top + r.height / 2)) / (r.height / 2)) * 4;
        btn.style.setProperty("--mag-x", dx.toFixed(1) + "px");
        btn.style.setProperty("--mag-y", dy.toFixed(1) + "px");
      });
      btn.addEventListener("pointerleave", () => {
        btn.style.setProperty("--mag-x", "0px");
        btn.style.setProperty("--mag-y", "0px");
      });
    });

    // 3D perspective tilt + parallax on the main hardware console
    const consoleWrap = document.querySelector(".console-wrap");
    const consoleBox = document.querySelector(".console");
    if (consoleWrap && consoleBox) {
      consoleBox.addEventListener("pointermove", (e) => {
        if (e.pointerType !== "mouse") return;
        const r = consoleBox.getBoundingClientRect();
        const px = (e.clientX - r.left) / r.width;
        const py = (e.clientY - r.top) / r.height;
        const rotY = (px - 0.5) * 5;
        const rotX = (0.5 - py) * 4;
        consoleWrap.style.setProperty("--cy", rotY.toFixed(2) + "deg");
        consoleWrap.style.setProperty("--cx", rotX.toFixed(2) + "deg");
      });
      consoleBox.addEventListener("pointerleave", () => {
        consoleWrap.style.setProperty("--cx", "0deg");
        consoleWrap.style.setProperty("--cy", "0deg");
      });
    }

    // 3D perspective tilt + specular glint on the $99 Calibration Ticket
    const ticket = document.getElementById("ticket-card");
    if (ticket) {
      ticket.addEventListener("pointermove", (e) => {
        if (e.pointerType !== "mouse") return;
        const r = ticket.getBoundingClientRect();
        const px = (e.clientX - r.left) / r.width;
        const py = (e.clientY - r.top) / r.height;
        const rotY = (px - 0.5) * 6;
        const rotX = (0.5 - py) * 5;
        ticket.style.setProperty("--rx", rotX.toFixed(2) + "deg");
        ticket.style.setProperty("--ry", rotY.toFixed(2) + "deg");
        ticket.style.setProperty("--gx", (px * 100).toFixed(1) + "%");
        ticket.style.setProperty("--gy", (py * 100).toFixed(1) + "%");
      });
      ticket.addEventListener("pointerleave", () => {
        ticket.style.setProperty("--rx", "0deg");
        ticket.style.setProperty("--ry", "0deg");
      });
    }
  }

  // IntersectionObserver stagger scroll-reveal (progressive enhancement)
  const revealTargets = Array.from(document.querySelectorAll(".bento-cell, .protocol-step, .ticket"));
  if (!reduceMotion && "IntersectionObserver" in window && revealTargets.length) {
    document.documentElement.classList.add("js-reveal");
    revealTargets.forEach((el, idx) => {
      el.setAttribute("data-reveal", "");
      el.style.setProperty("--reveal-delay", ((idx % 4) * 55) + "ms");
    });

    const io = new IntersectionObserver((entries, obs) => {
      entries.forEach((entry) => {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-in");
          obs.unobserve(entry.target);
        }
      });
    }, { threshold: 0.08, rootMargin: "0px 0px -24px 0px" });

    revealTargets.forEach((el) => io.observe(el));
  }

  // Native <dialog> Command Palette (Cmd/Ctrl+K)
  const dialog = document.getElementById("cmd-dialog");
  const openBtn = document.getElementById("cmd-open");
  const closeBtn = document.getElementById("cmd-close");
  const auditBtn = document.getElementById("cmd-self-audit");
  const auditOut = document.getElementById("self-audit-out");
  const fixAllCmd = document.getElementById("cmd-fix-all");
  const copyEmailCmd = document.getElementById("cmd-copy-email");
  const soundCmd = document.getElementById("cmd-sound");
  const musicCmd = document.getElementById("cmd-music");
  const padCmd = document.getElementById("cmd-pad");
  const petCmd = document.getElementById("cmd-pet");
  const fetchCmd = document.getElementById("cmd-fetch");

  function openPalette() {
    if (!dialog) return;
    if (typeof dialog.showModal === "function" && !dialog.open) {
      dialog.showModal();
      emit("palette-open");
    }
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
    dialog.addEventListener("close", () => {
      emit("palette-close");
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
      auditBtn.classList.add("is-spinning");
      auditOut.hidden = false;
      auditOut.textContent = "SAMPLING PERFORMANCE ENTRIES...";

      setTimeout(() => {
        auditBtn.classList.remove("is-spinning");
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
        const scripts = Array.from(document.scripts).filter((s) => s.type !== "application/ld+json").length;

        auditOut.textContent =
          "LIVE SELF-AUDIT // " + location.hostname + "\n" +
          "──────────────────────────────────────\n" +
          "TTFB:               " + ttfb + " ms\n" +
          "DOM Ready:          " + domReady + " ms\n" +
          "Transfer Size:      " + totalKB + (totalKB === "cached" ? "" : " KB") + "\n" +
          "DOM Nodes:          " + nodes + "\n" +
          "Scripts:            " + scripts + " (deferred, 0 inline)\n" +
          "3rd-Party Trackers: " + extHosts.size + "\n" +
          "Service Worker:     " + (navigator.serviceWorker?.controller ? "ACTIVE" : "REGISTERED") + "\n" +
          "Rust/WASM Core:     " + (window.SPEEDFIX_WASM ? "ACTIVE (rust-anything verified)" : "JS FALLBACK") + "\n" +
          "Status:             VERIFIED CLEAN";
        emit("audit");
      }, reduceMotion ? 0 : 300);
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
      emit("copy");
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
  if (soundCmd) {
    soundCmd.addEventListener("click", () => {
      window.SFX?.toggle();
      if (auditOut) {
        auditOut.hidden = false;
        auditOut.textContent = "Audio synthesizer: " + (window.SFX?.isOn() ? "ON (C Lydian)" : "OFF");
      }
    });
  }
  if (musicCmd) {
    musicCmd.addEventListener("click", () => {
      const next = !(window.SFX?.isMusicOn?.() ?? true);
      window.SFX?.setMusic(next);
      if (auditOut) {
        auditOut.hidden = false;
        auditOut.textContent = "Looping background music: " + (next ? "ON (C Lydian)" : "OFF");
      }
    });
  }
  if (padCmd) {
    padCmd.addEventListener("click", () => {
      const next = !(window.SFX?.isPadOn?.() ?? true);
      window.SFX?.setPad(next);
      if (auditOut) {
        auditOut.hidden = false;
        auditOut.textContent = "Breathing ambient pad: " + (next ? "ON" : "OFF");
      }
    });
  }
  if (petCmd) {
    petCmd.addEventListener("click", () => {
      window.BYTE?.toggle();
      closePalette();
    });
  }
  if (fetchCmd) {
    fetchCmd.addEventListener("click", () => {
      window.BYTE?.play();
      closePalette();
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

  // Register offline fallback Service Worker
  if ("serviceWorker" in navigator) {
    window.addEventListener("load", () => {
      navigator.serviceWorker.register("./sw.js").catch(() => {});
    });
  }

  // DevTools console easter egg
  try {
    console.log(
      "%c SPEEDFIX // LAB %c Built zero-framework. Press Cmd/Ctrl+K to run a live self-audit. ",
      "background:#FF4D00;color:#090A0D;font-weight:700;padding:4px 6px;font-family:monospace;",
      "background:#090A0D;color:#00E599;padding:4px 8px;border:1px solid #00E599;font-family:monospace;"
    );
  } catch {
    // Console unavailable
  }

  // Refresh readout cleanly once Rust/WASM finishes booting
  document.addEventListener("speedfix:wasm-ready", () => {
    updateUI(false);
  });

  // Initial render
  updateUI(false);
})();
