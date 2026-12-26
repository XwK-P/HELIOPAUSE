# helio-render-plume

The light of an exhaust jet, worked out once per engine and handed to the graphics card as a table.

**Governed by** PRP-M21 (the jet) and PRP-M22 (its light) in [docs/simulation/02-propulsion.md](../../docs/simulation/02-propulsion.md).

| Part | Does |
|---|---|
| `inviscid.rs` | Marches the supersonic jet downstream, so that the shock diamonds fall where they must |
| `glow.rs` | Light and absorption of soot and sodium at a temperature, density and mixture |
| `table.rs` | Mixes the two over distance, radius and chamber pressure, from the first smoky flame to full power, and sums the light of eight pieces of the jet |

The gas leaves the nozzle straight and even, as in the simulation's own flow solution. The angle of the bell's wall is not used: with it the jet swells at the lip and every bright spot sits 0.2 to 0.3 m too low. One level of the table lies at full pressure exactly, because a look between two levels blends spots that stand at different places.

**Checks:** the free jet gives 6,900 cd within a fifth, pressure and temperature on the axis within a tenth, the shutdown flare within a factor of three of the simulation at every pressure and within a fifth at its peak, and the simulation team's own table of soot and sodium.

**Known difference:** a smoky flame is drawn 560 K colder with six times the soot. That leaves its light alone and gives it its orange, which PRP-M22 allows (it sets the amount of soot by judgment).

**Known difference:** the bright spots stand where the direction wants them and fade as it asks, but they are longer than the 0.2 m it gives: 0.35 m for the first and 0.6 m for the second, between the points half as high as their tops. The simulation's own flow solution has them as long (the row "Core brightness from the side" of its table along the axis).
