(() => {
  const states = {
    before: {
      total: "4.6 s",
      verdict: "Poor mobile LCP",
      verdictClass: "is-warn",
      caption: "Illustrative unoptimized SaaS hero: lazy-loaded PNG, blocking scripts, missing dimensions.",
      bars: [
        { id: "ttfb", label: "TTFB", value: "620 ms", pct: 13.5, offset: 0, note: "13%" },
        { id: "delay", label: "Resource load delay", value: "1,420 ms", pct: 30.9, offset: 13.5, note: "31%" },
        { id: "load", label: "Download duration", value: "1,680 ms", pct: 36.5, offset: 44.4, note: "37%" },
        { id: "render", label: "Element render delay", value: "880 ms", pct: 19.1, offset: 80.9, note: "19%" }
      ],
      metrics: [
        { label: "CLS", value: "0.19", status: "is-warn" },
        { label: "INP", value: "260 ms", status: "is-warn" },
        { label: "WCAG AA errors", value: "7 critical", status: "is-warn" }
      ],
      codeTitle: "Before: delays hero discovery and blocks first paint",
      code: `<script src="/assets/ui-bundle.js"></script>\n<img src="/hero.png" loading="lazy">`
    },
    after: {
      total: "1.8 s",
      verdict: "Good mobile LCP",
      verdictClass: "is-ok",
      caption: "Target after copy-paste patches: eager AVIF/WebP hero, deferred JS, explicit dimensions.",
      bars: [
        { id: "ttfb", label: "TTFB", value: "580 ms", pct: 12.6, offset: 0, note: "32%" },
        { id: "delay", label: "Resource load delay", value: "140 ms", pct: 3.1, offset: 12.6, note: "8%" },
        { id: "load", label: "Download duration", value: "920 ms", pct: 20.0, offset: 15.7, note: "51%" },
        { id: "render", label: "Element render delay", value: "160 ms", pct: 3.5, offset: 35.7, note: "9%" }
      ],
      metrics: [
        { label: "CLS", value: "0.01", status: "is-ok" },
        { label: "INP", value: "110 ms", status: "is-ok" },
        { label: "WCAG AA errors", value: "0 critical", status: "is-ok" }
      ],
      codeTitle: "After: immediate discovery, zero shift, deferred scripts",
      code: `<script src="/assets/ui-bundle.js" defer></script>\n<img src="/hero-1200.avif" width="1200" height="675"\n     fetchpriority="high" alt="Live dashboard preview">`
    }
  };

  const tabs = Array.from(document.querySelectorAll('[role="tab"][data-mode]'));
  const totalEl = document.getElementById("wf-total");
  const verdictEl = document.getElementById("wf-verdict");
  const captionEl = document.getElementById("wf-caption");
  const codeTitleEl = document.getElementById("wf-code-title");
  const codeEl = document.getElementById("wf-code");
  const panelEl = document.getElementById("wf-panel");

  function setMode(mode) {
    const data = states[mode];
    if (!data) return;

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

    data.bars.forEach((b) => {
      const row = document.getElementById("wf-row-" + b.id);
      if (!row) return;
      const val = row.querySelector(".wf-val");
      const share = row.querySelector(".wf-share");
      const fill = row.querySelector(".wf-fill");
      if (val) val.textContent = b.value;
      if (share) share.textContent = b.note;
      if (fill) {
        fill.style.marginLeft = b.offset + "%";
        fill.style.width = Math.max(b.pct, 2.5) + "%";
        fill.className = "wf-fill " + (mode === "after" ? "is-ok" : "is-warn");
      }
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

  // Copy email convenience control with live screen-reader status
  const copyBtn = document.getElementById("copy-email-btn");
  const copyStatus = document.getElementById("copy-email-status");
  if (copyBtn && copyStatus) {
    copyBtn.addEventListener("click", async () => {
      const email = copyBtn.dataset.email || "sahalannabil2525@gmail.com";
      try {
        await navigator.clipboard.writeText(email);
        copyStatus.textContent = "Email copied to clipboard.";
        copyBtn.textContent = "Copied email";
        setTimeout(() => {
          copyBtn.textContent = "Copy email address";
          copyStatus.textContent = "";
        }, 2600);
      } catch {
        copyStatus.textContent = "Copy unavailable. Email: " + email;
      }
    });
  }
})();
