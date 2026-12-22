## `sw-logic-rs` in Rust

![sw-logic-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `sw-logic.mjs` (TypeScript/JavaScript) |
| Comparison | exact |
| Recorded cases matched | 523 / 523 |
| Speedup, call included | 39x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 523 recorded cases) |
| Switched on | off |
| End state | not chosen |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `classifySwRequest` | 290 | 21 ns | 1.5 µs | 70x slower |
| `shouldDeleteCache` | 233 | 16 ns | 339 ns | 22x slower |

Measured with `rust-anything report` on x86_64, 4 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
