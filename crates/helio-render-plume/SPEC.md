# helio-render-plume

The light of an exhaust jet, worked out once per engine and handed to the graphics card as a table.

**Governed by** PRP-M21 (the jet) and PRP-M22 (its light) in [docs/simulation/02-propulsion.md](../../docs/simulation/02-propulsion.md).

| Part | Does |
|---|---|
| `inviscid.rs` | Marches the supersonic jet downstream, so that the shock diamonds fall where they must |
| `glow.rs` | Light and absorption of soot and sodium at a temperature, density and mixture |
| `table.rs` | Mixes the two over distance, radius and chamber pressure, from the first smoky flame to full power, and sums the light of eight pieces of the jet |

**Checks:** the free jet gives 6,900 cd within a fifth, pressure and temperature on the axis within a tenth, the shutdown flare within a factor of three of the simulation at every pressure and within a fifth at its peak, and the simulation team's own table of soot and sodium.

**Known difference:** a smoky flame is drawn 560 K colder with six times the soot. That leaves its light alone and gives it its orange, which PRP-M22 allows (it sets the amount of soot by judgment).
