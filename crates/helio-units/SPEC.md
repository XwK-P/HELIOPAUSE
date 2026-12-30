# helio-units

Physical constants, the units of the documents turned into ours, and the grammar of numbers and expressions that content files and Procedures share.

**Governed by** [docs/simulation/00-foundations.md](../../docs/simulation/00-foundations.md), section 3, and [constants.md](../../docs/simulation/reference/constants.md), which holds the values and their sources. The grammar is in [docs/tech/05](../../docs/tech/05-procedures-and-mods.md), section 5, and the steps are in [06](../../docs/tech/06-content-and-assets.md), section 7.1.

**Rules**
- The simulation computes in SI alone. A document's kilometers and degrees become meters and radians here.
- One parser reads the expressions of both. What a content file may not use, its loader refuses.
- A step turns a count into SI in one place only, `Step::si`.
- Ticks and seconds are the business of `helio-time`. `G0`, `R_U` and `ATM` are still in `helio-math`, where the night engine reads them.
- Constants of a single model stay with it. GMs and radii of bodies are in `helio-ephemeris`.
