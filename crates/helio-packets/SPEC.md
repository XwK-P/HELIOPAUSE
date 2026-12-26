# helio-packets

Quantities that pass between physics crates, which may not depend on each other. The first is `Plume`: the exhaust as it leaves the nozzle.

**Governed by** [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 6, and the packet's owner: `Plume` belongs to [02-propulsion.md](../../docs/simulation/02-propulsion.md), section 5.

**Rules**
- SI units, `f64`, `no_std`. One owner writes a packet, anyone reads it.
- `Plume::expanded()` is the jet once its pressure has settled to the air's. Use it for speed and Mach number, never the nozzle's own values.
