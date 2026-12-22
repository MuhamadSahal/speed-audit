## `core-rs` in Rust

![core-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `core.mjs` (TypeScript/JavaScript) |
| Comparison | loosened: float tolerance 0.000000001 |
| Recorded cases matched | 995 / 995 |
| Speedup, call included | 1.2x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 995 recorded cases) |
| Switched on | off |
| End state | not chosen |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `computeLcpMetrics` | 16 | 748 ns | 984 ns | 1.3x slower |
| `computeOdometerMs` | 236 | 43 ns | 86 ns | 2.0x slower |
| `stepPetFall` | 262 | 227 ns | 340 ns | 1.5x slower |
| `composeByteSprite` | 236 | 2.0 µs | 794 ns | 2.5x |
| `generateReverbChunk` | 245 | 2.0 µs | 3.1 µs | 1.6x slower |

Measured with `rust-anything report` on x86_64, 4 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
