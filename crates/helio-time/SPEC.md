# helio-time

The campaign clock, and dates in UTC.

**Governed by** [docs/tech/02](../../docs/tech/02-simulation-runtime.md), section 3, and [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 3.

**Rules**
- A `SimTime` is a whole number of 100 ns ticks of TDB since J2000. Seconds as `f64` exist only inside a model.
- A `Moment` is a tick and a part of one, for the stages of an integrator.
- `from_utc` does what NASA's SPICE toolkit does with `naif0012.tls`: its leap seconds, its formula for TDB minus TT, and TAI minus UTC held at 9 s before 1972. No model reads UTC.
