// Pure Service Worker routing and cache-pruning policy (bridged via rust-anything)

/**
 * Classify a fetch request: 0 = passthrough, 1 = network-first HTML, 2 = cache-first static.
 * @param {string} method
 * @param {string} reqOrigin
 * @param {string} selfOrigin
 * @param {string} mode
 * @param {string} pathname
 * @returns {number}
 */
export function classifySwRequest(method, reqOrigin, selfOrigin, mode, pathname) {
  if (method !== "GET") return 0;
  if (reqOrigin !== selfOrigin) return 0;
  if (mode === "navigate") return 1;
  if (
    pathname.endsWith("/favicon.svg") ||
    pathname.endsWith("/offline.html") ||
    pathname.endsWith("/speedfix_web_bg.wasm")
  ) {
    return 2;
  }
  return 0;
}

/**
 * Return true if a cache key should be deleted during Service Worker activate.
 * @param {string} cacheKey
 * @param {string} activeCache
 * @returns {boolean}
 */
export function shouldDeleteCache(cacheKey, activeCache) {
  return cacheKey !== activeCache;
}
