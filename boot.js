import init, { start } from "./wasm/speedfix_web.js?v=wild8";

init({ module_or_path: "./wasm/speedfix_web_bg.wasm?v=wild8" })
  .then(() => start())
  .catch((err) => {
    document.documentElement.dataset.wasm = "error";
    console.error("SPEEDFIX WASM boot failed:", err);
  });
