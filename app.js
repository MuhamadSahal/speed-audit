(() => {
  const states = {
    before: {
      total: "4.6 s",
      verdict: "Poor mobile LCP",
      verdictClass: "is-warn",
      caption: "Illustrative unoptimized SaaS hero: lazy-loaded PNG, blocking scripts, missing dimensions.",
      bars: {
        ttfb: { value: "620 ms", note: "13%" },
        delay: { value: "1,420 ms", note: "31%" },
        load: { value: "1,680 ms", note: "37%" },
        render: { value: "880 ms", note: "19%" }
      },
      metrics: [
        { value: "0.19", status: "is-warn" },
        { value: "260 ms", status: "is-warn" },
        { value: "7 critical", status: "is-warn" }
      ],
      codeTitle: "Before: delays hero discovery and blocks first paint",
      code: `<script src="/assets/ui-bundle.js"></script>\n<img src="/hero.png" loading="lazy">`
    },
    after: {
      total: "1.8 s",
      verdict: "Good mobile LCP",
      verdictClass: "is-ok",
      caption: "Target after patches: eager AVIF/WebP hero, deferred JS, explicit dimensions.",
      bars: {
        ttfb: { value: "580 ms", note: "32%" },
        delay: { value: "140 ms", note: "8%" },
        load: { value: "920 ms", note: "51%" },
        render: { value: "160 ms", note: "9%" }
      },
      metrics: [
        { value: "0.01", status: "is-ok" },
        { value: "110 ms", status: "is-ok" },
        { value: "0 critical", status: "is-ok" }
      ],
      codeTitle: "After: immediate discovery, zero shift, deferred scripts",
      code: `<script src="/assets/ui-bundle.js" defer></script>\n<img src="/hero-1200.avif" width="1200" height="675"\n     fetchpriority="high" alt="Live dashboard preview">`
    }
  };

  const stage = document.getElementById("wf-stage");
  const tabs = Array.from(document.querySelectorAll('[role="tab"][data-mode]'));
  const totalEl = document.getElementById("wf-total");
  const verdictEl = document.getElementById("wf-verdict");
  const captionEl = document.getElementById("wf-caption");
  const codeTitleEl = document.getElementById("wf-code-title");
  const codeEl = document.getElementById("wf-code");
  const panelEl = document.getElementById("wf-panel");
  const liveEl = document.getElementById("wf-live");

  function setMode(mode) {
    const data = states[mode];
    if (!data) return;

    if (stage) stage.dataset.mode = mode;

    tabs.forEach((tab) => {
      const selected = tab.dataset.mode === mode;
      tab.setAttribute("aria-selected", String(selected));
      tab.tabIndex = selected ? 0 : -1;
    });

    if (panelEl) {
      const activeTab = tabs.find((t) => t.dataset.mode === mode);
      if (activeTab) panelEl.setAttribute("aria-labelledby", activeTab.id);
    }

    if (totalEl) totalEl.textContent = data.total;
    if (verdictEl) {
      verdictEl.textContent = data.verdict;
      verdictEl.className = "wf-verdict " + data.verdictClass;
    }
    if (captionEl) captionEl.textContent = data.caption;

    Object.entries(data.bars).forEach(([id, meta]) => {
      const row = document.getElementById("wf-row-" + id);
      if (!row) return;
      const val = row.querySelector(".wf-val");
      const share = row.querySelector(".wf-share");
      if (val) val.textContent = meta.value;
      if (share) share.textContent = meta.note;
    });

    const metricNodes = document.querySelectorAll("[data-metric]");
    data.metrics.forEach((m, idx) => {
      const node = metricNodes[idx];
      if (!node) return;
      node.textContent = m.value;
      node.className = "wf-metric-val " + m.status;
    });

    if (codeTitleEl) codeTitleEl.textContent = data.codeTitle;
    if (codeEl) codeEl.textContent = data.code;
    if (liveEl) {
      liveEl.textContent = "Showing " + (mode === "after" ? "after fixes" : "before fixes") + ": " + data.total + ", " + data.verdict + ".";
    }
  }

  tabs.forEach((tab, index) => {
    tab.addEventListener("click", () => setMode(tab.dataset.mode));
    tab.addEventListener("keydown", (e) => {
      let next = index;
      if (e.key === "ArrowRight" || e.key === "ArrowDown") next = (index + 1) % tabs.length;
      else if (e.key === "ArrowLeft" || e.key === "ArrowUp") next = (index - 1 + tabs.length) % tabs.length;
      else if (e.key === "Home") next = 0;
      else if (e.key === "End") next = tabs.length - 1;
      else return;
      e.preventDefault();
      tabs[next].focus();
      setMode(tabs[next].dataset.mode);
    });
  });

  // Fallback for browsers without mutually exclusive <details name="">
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

  // Copy email with live <output> announcement
  const copyBtn = document.getElementById("copy-email-btn");
  const copyStatus = document.getElementById("copy-email-status");
  let copyTimer = null;
  if (copyBtn && copyStatus) {
    copyBtn.addEventListener("click", async () => {
      const email = copyBtn.dataset.email || "sahalannabil2525@gmail.com";
      clearTimeout(copyTimer);
      try {
        await navigator.clipboard.writeText(email);
        copyStatus.textContent = "Copied sahalannabil2525@gmail.com to clipboard.";
        copyBtn.textContent = "Email copied";
        copyTimer = setTimeout(() => {
          copyBtn.textContent = "Copy email address";
          copyStatus.textContent = "";
        }, 2800);
      } catch {
        copyStatus.textContent = "Select and copy manually: " + email;
      }
    });
  }
})();
