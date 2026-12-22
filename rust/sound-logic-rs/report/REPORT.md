## `sound-logic-rs` in Rust

![sound-logic-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `sound-logic.mjs` (TypeScript/JavaScript) |
| Comparison | loosened: float tolerance 0.000000001 |
| Recorded cases matched | 857 / 857 |
| Speedup, call included | 1.7x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 857 recorded cases) |
| Switched on | off |
| End state | not chosen |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `getMusicStep` | 25 | 794 ns | 817 ns | 1.0x slower |
| `getBreakerSynth` | 43 | 144 ns | 225 ns | 1.6x slower |
| `getClickScaleFreq` | 25 | 53 ns | 94 ns | 1.8x slower |
| `getSectionBellFreq` | 25 | 63 ns | 93 ns | 1.5x slower |
| `generateWhiteNoiseChunk` | 227 | 712 ns | 921 ns | 1.3x slower |
| `generateBrownNoiseChunk` | 235 | 991 ns | 1.6 µs | 1.6x slower |
| `computeEqBars` | 252 | 188 ns | 287 ns | 1.5x slower |
| `getDroneFreq` | 25 | 18 ns | 96 ns | 5.4x slower |

Measured with `rust-anything report` on x86_64, 4 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
