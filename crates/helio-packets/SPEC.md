# helio-packets

What passes between the owners of the physics, who may not depend on each other: flows, contents, masses, forces, the air, health and power, and `Plume`, the exhaust as it leaves the nozzle.

**Governed by** [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 6, whose table names each packet and its owner. `Plume` belongs to [02-propulsion.md](../../docs/simulation/02-propulsion.md), section 5.

**Rules**
- SI units, `f64`, `no_std`. One owner writes a packet, anyone reads it.
- `models` holds the traits through which one part of the physics asks another during a step. The scheduler joins them.
- A packet of the table that The Stand doesn't need comes with the package that needs it.
- `Plume::expanded()` is the jet once its pressure has settled to the air's. Use it for speed and Mach number, never the nozzle's own values.
