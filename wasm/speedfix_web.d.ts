/* tslint:disable */
/* eslint-disable */

export function clampPetX(val: number, inner_width: number, pet_w: number): number;

export function classifySwRequest(method: string, req_origin: string, self_origin: string, mode: string, pathname: string): number;

export function composeByteSprite(eyes_mode: number, mouth_mode: number, tail_mode: number, legs_mode: number): string;

export function computeEqBars(avg_byte: number, bin2: number, bin4: number, bin7: number, bin11: number, prev_smooth: number): Float64Array;

export function computeFollowTarget(cursor_x: number, pet_x: number, inner_width: number, pet_w: number): Float64Array;

export function computeHeldPose(client_y: number, inner_height: number, pet_w: number, prev_drag_vx: number, dx: number): Float64Array;

export function computeLcpMetrics(sw1: boolean, sw2: boolean, sw3: boolean, sw4: boolean): Float64Array;

export function computeMagnetic(client_x: number, client_y: number, left: number, top: number, width: number, height: number, max_x: number, max_y: number): Float64Array;

export function computeOdometerMs(start_ms: number, target_ms: number, elapsed_ms: number, duration_ms: number): number;

export function computeScrollPct(scroll_y: number, scroll_height: number, inner_height: number): number;

export function computeShadow(total_lift: number): Float64Array;

export function computeTilt(client_x: number, client_y: number, left: number, top: number, width: number, height: number, max_rot_x: number, max_rot_y: number): Float64Array;

export function formatPatchDiff(sw1: boolean, sw2: boolean, sw3: boolean, sw4: boolean): string;

export function formatPatchTitle(sw1: boolean, sw2: boolean, sw3: boolean, sw4: boolean): string;

export function formatSelfAudit(hostname: string, ttfb: number, dom_ready: number, transfer_kb: string, dom_nodes: number, script_count: number, tracker_count: number, sw_active: boolean): string;

export function formatTabTitle(total_ms: number, is_hidden: boolean): string;

export function generateBrownNoiseChunk(offset: number, count: number, seed: number, init_last: number): Float64Array;

export function generateReverbChunk(offset: number, count: number, total_len: number, seed: number, decay_exp: number): Float64Array;

export function generateWhiteNoiseChunk(offset: number, count: number, seed: number): Float64Array;

export function getBreakerSynth(index: number, on: boolean): Float64Array;

export function getClickScaleFreq(click_idx: number): number;

export function getDroneFreq(idx: number): number;

export function getMusicStep(step_idx: number): Float64Array;

export function getSectionBellFreq(section_idx: number): number;

export function pickPetLine(category: number, index: number): string;

export function shouldDeleteCache(cache_key: string, active_cache: string): boolean;

/**
 * Boot the entire SPEEDFIX // LAB web application inside WebAssembly.
 */
export function start(): void;

export function stepArrivalDrop(elapsed_ms: number): Float64Array;

export function stepBallProjectile(ball_x: number, ball_y: number, vx: number, vy: number, bounces: number, inner_width: number, gravity: number): Float64Array;

export function stepHopArc(elapsed_ms: number, duration_ms: number, height: number): Float64Array;

export function stepPetFall(lift: number, vy: number, x: number, vx: number, min_x: number, max_x: number, gravity: number): Float64Array;

export function stepPetMove(x: number, target_x: number, ball_fetching: boolean): Float64Array;

export function stepReticleLerp(cur_x: number, cur_y: number, target_x: number, target_y: number, factor: number): Float64Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly clampPetX: (a: number, b: number, c: number) => [number, number, number];
    readonly classifySwRequest: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => [number, number, number];
    readonly composeByteSprite: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly computeEqBars: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number, number, number];
    readonly computeFollowTarget: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly computeHeldPose: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly computeLcpMetrics: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly computeMagnetic: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number, number];
    readonly computeOdometerMs: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly computeScrollPct: (a: number, b: number, c: number) => [number, number, number];
    readonly computeShadow: (a: number) => [number, number, number, number];
    readonly computeTilt: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number, number, number];
    readonly formatPatchDiff: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly formatPatchTitle: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly formatSelfAudit: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number, j: number) => [number, number, number, number];
    readonly formatTabTitle: (a: number, b: number) => [number, number, number, number];
    readonly generateBrownNoiseChunk: (a: number, b: number, c: number, d: number) => [number, number, number, number];
    readonly generateReverbChunk: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly generateWhiteNoiseChunk: (a: number, b: number, c: number) => [number, number, number, number];
    readonly getBreakerSynth: (a: number, b: number) => [number, number, number, number];
    readonly getClickScaleFreq: (a: number) => [number, number, number];
    readonly getDroneFreq: (a: number) => [number, number, number];
    readonly getMusicStep: (a: number) => [number, number, number, number];
    readonly getSectionBellFreq: (a: number) => [number, number, number];
    readonly pickPetLine: (a: number, b: number) => [number, number, number, number];
    readonly shouldDeleteCache: (a: number, b: number, c: number, d: number) => [number, number, number];
    readonly start: () => [number, number];
    readonly stepArrivalDrop: (a: number) => [number, number, number, number];
    readonly stepBallProjectile: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number, number];
    readonly stepHopArc: (a: number, b: number, c: number) => [number, number, number, number];
    readonly stepPetFall: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number, number, number];
    readonly stepPetMove: (a: number, b: number, c: number) => [number, number, number, number];
    readonly stepReticleLerp: (a: number, b: number, c: number, d: number, e: number) => [number, number, number, number];
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke___wasm_bindgen_89a99cb48b0aa25b___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke___wasm_bindgen_89a99cb48b0aa25b___JsValue______true__34: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke___wasm_bindgen_89a99cb48b0aa25b___JsValue______true__35: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke___wasm_bindgen_89a99cb48b0aa25b___JsValue______true__36: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke___wasm_bindgen_89a99cb48b0aa25b___JsValue______true__37: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_89a99cb48b0aa25b___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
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
