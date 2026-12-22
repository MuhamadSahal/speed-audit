import init, {
  computeLcpMetrics,
  computeOdometerMs,
  stepPetFall,
  composeByteSprite,
  generateReverbChunk
} from "./wasm/core_rs.js?v=wild6";

async function boot() {
  try {
    await init({ module_or_path: "./wasm/core_rs_bg.wasm?v=wild6" });
    window.SPEEDFIX_WASM = {
      computeLcpMetrics,
      computeOdometerMs,
      stepPetFall,
      composeByteSprite,
      generateReverbChunk
    };
    document.documentElement.dataset.wasm = "ready";
    document.dispatchEvent(new CustomEvent("speedfix:wasm-ready"));
  } catch {
    document.documentElement.dataset.wasm = "fallback";
  }
}

boot();
