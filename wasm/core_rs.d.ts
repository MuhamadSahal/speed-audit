/* tslint:disable */
/* eslint-disable */

export function composeByteSprite(eyes_mode: number, mouth_mode: number, tail_mode: number, legs_mode: number): string;

export function computeLcpMetrics(sw1: boolean, sw2: boolean, sw3: boolean, sw4: boolean): Float64Array;

export function computeOdometerMs(start_ms: number, target_ms: number, elapsed_ms: number, duration_ms: number): number;

export function generateReverbChunk(offset: number, count: number, total_len: number, seed: number, decay_exp: number): Float64Array;

export function stepPetFall(lift: number, vy: number, x: number, vx: number, min_x: number, max_x: number, gravity: number): Float64Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly composeByteSprite: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly computeLcpMetrics: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly computeOdometerMs: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly generateReverbChunk: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly stepPetFall: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
