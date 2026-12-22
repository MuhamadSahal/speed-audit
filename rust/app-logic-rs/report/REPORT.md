## `app-logic-rs` in Rust

![app-logic-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `app-logic.mjs` (TypeScript/JavaScript) |
| Comparison | loosened: float tolerance 0.000000001 |
| Recorded cases matched | 1365 / 1365 |
| Speedup, call included | 3.5x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 1365 recorded cases) |
| Switched on | off |
| End state | not chosen |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `formatPatchDiff` | 16 | 172 ns | 574 ns | 3.3x slower |
| `formatPatchTitle` | 16 | 20 ns | 269 ns | 13x slower |
| `formatTabTitle` | 43 | 104 ns | 688 ns | 6.6x slower |
| `computeScrollPct` | 226 | 33 ns | 109 ns | 3.2x slower |
| `computeTilt` | 271 | 209 ns | 295 ns | 1.4x slower |
| `computeMagnetic` | 271 | 202 ns | 251 ns | 1.2x slower |
| `stepReticleLerp` | 244 | 150 ns | 275 ns | 1.8x slower |
| `formatSelfAudit` | 278 | 297 ns | 2.3 µs | 7.8x slower |

Measured with `rust-anything report` on x86_64, 4 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
