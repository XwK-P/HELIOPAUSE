# helio-math

The mathematics of the core. Every machine gets the same bits from it.

**Governed by** [docs/tech/07](../../docs/tech/07-testing-and-build.md), section 3, and [docs/tech/02](../../docs/tech/02-simulation-runtime.md), section 14.

| File | What it is for |
|---|---|
| `lib.rs` | Functions such as `sin`, from `libm` and nowhere else. `min` and `max` of our own, because the built-in ones treat NaN differently between targets |
| `vec.rs` | `DVec3`: a place, a velocity or a direction |
| `chebyshev.rs` | The series in which the planets are stored, with first and second derivatives |
| `bernstein.rs` | Polynomials on one stretch whose coefficients prove where there is no zero. The search for events stands on it |
| `chance.rs` | Repeatable chance |
| `digest.rs` | The fingerprint of a state |
| `state.rs` | `state!`, which declares a struct of the campaign's state. Every field says whether it is saved and hashed, or it doesn't compile |

**Rules**
- No fused multiply-add, no clock, no global state. The core uses no other library, not even `glam`.
