## `pet-logic-rs` in Rust

![pet-logic-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `pet-logic.mjs` (TypeScript/JavaScript) |
| Comparison | loosened: float tolerance 0.000000001 |
| Recorded cases matched | 1681 / 1681 |
| Speedup, call included | 1.8x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 1681 recorded cases) |
| Switched on | off |
| End state | not chosen |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `clampPetX` | 227 | 40 ns | 83 ns | 2.1x slower |
| `computeFollowTarget` | 236 | 156 ns | 209 ns | 1.3x slower |
| `stepPetMove` | 216 | 164 ns | 238 ns | 1.4x slower |
| `stepArrivalDrop` | 27 | 139 ns | 208 ns | 1.5x slower |
| `stepHopArc` | 227 | 183 ns | 226 ns | 1.2x slower |
| `computeShadow` | 25 | 137 ns | 182 ns | 1.3x slower |
| `stepBallProjectile` | 263 | 181 ns | 317 ns | 1.7x slower |
| `computeHeldPose` | 243 | 144 ns | 248 ns | 1.7x slower |
| `pickPetLine` | 217 | 52 ns | 407 ns | 7.8x slower |

Measured with `rust-anything report` on x86_64, 4 cores, Windows: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
