# helio-units

Physical constants, and the units of the documents turned into ours.

**Governed by** [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 3, and [constants.md](../../docs/simulation/reference/constants.md), which holds the values and their sources.

**Rules**
- The simulation computes in SI alone. A document's kilometers and degrees become meters and radians here.
- Ticks and seconds are the business of `helio-time`. `G0`, `R_U` and `ATM` are still in `helio-math`, where the night engine reads them.
- Constants of a single model stay with it. GMs and radii of bodies are in `helio-ephemeris`.
