# sim-propulsion

Engines, their exhaust and their tanks. A core crate: `no_std`, `f64`, mathematics only through `helio-math`.

**Governing documents** (simulation team): `02-propulsion.md`, and `missions/first-static-firing.md` for the one engine built so far. Where this crate and a document disagree, the document wins, except for the differences below.

## What it does

| Part | File | Model |
|---|---|---|
| Combustion of oxygen with 75% alcohol | `combustion.rs`, `tables/` | PRP-M1, a table of 37 mixture ratios, 7 pressures and 6 area ratios |
| Thrust and flow of a real nozzle; flow separation | `performance.rs` | PRP-M2, M3 |
| Engine map read while running | `jet.rs` | PRP-M4 |
| From choices to an engine; hidden offsets | `design.rs` | PRP-M4, M5, M18 |
| Shaft, pumps, cavitation | `shaft.rs` | PRP-M7, M8 |
| Valve times and leads | `valves.rs` | PRP-M7, first-static-firing sections 1 and 2 |
| Phases, trips, one 10 ms step | `run.rs` | PRP-M7 |
| Wall at throat and lip; pump chilldown | `wall.rs`, `chill.rs` | PRP-M6, M7 |
| PLUME packet, thrust, soot | `readout.rs` | PRP section 5, M22 |
| Tanks with one gas zone | `tank.rs` | PRP-M17, M22 for the vent |

`Engine` holds what never changes while it runs, `EngineState` what does. `Engine::step` moves a state on by one step and returns what it drew from the tanks. Nothing here reads a clock or draws a random number outside `helio-math::chance`.

## The engine of the first static firing

93.0 kN at sea level, 44.9 kg/s, 16 bar, mixture ratio 1.30, area ratio 4, exit radius 0.240 m. The exit is at 0.767 atm, Mach 2.51 and 2,196 K, with a ratio of specific heats of 1.171 and a gas constant of 345 J/(kg K). Time 0 is the start command. First flame comes at 0.31 s and 90% at 1.07 s. The valves shut 3.2 s after cutoff, or 0.7 s after one in the first two seconds of thrust.

## Promises

- The same calls give the same bits on every machine.
- With no flow, thrust, exhaust speed, Mach number, mass flow and soot are exactly 0. Radius, temperature and gas properties keep a value, so nobody divides by zero.
- `Plume.separation_radius` equals `exit_radius` exactly when the nozzle flows full.

## Choices that the documents leave open or that differ

- **Exit state.** PLUME carries the gas of the whole flow at one mixture ratio, burned completely, as the mission page does. Thrust and flow include the losses and the cooler wall layer of PRP-M2.
- **Chamber gauge.** The document's pressure starts from 0. `chamber_share` is that value. `pressure` is absolute and never below the outside pressure.
- **Inlet pressure** counts as its difference from the design value, added to the document's 0.03. It holds for the whole step, and the flow that fits a short suction is found for it. `helio-core` takes the line's loss from the flow of the step before, so chamber pressure still swings for about 0.1 s when a tank loses its pressure all at once.
- **Load cell.** `Engine::thrust` adds 0.6 kN from the turbine's steam. `Plume.thrust` does not.
- **Ours:** 0.45 kg of leftover alcohol, slow hunting and roughness of under 1%, pumps that churn to a stop in 5 s behind shut valves, and a stop when a tank holds 1.1 s of rated flow.
- **Oxygen boil-off** is 60 g/s, from 6 m² of bare metal. The page has 7 m² and 70 g/s. The vent's cloud would show the change, so it waits until the look of the scene has been judged.
- **Older design figures**, for the same reason. The pumps deliver 1.12 and 1.46 times chamber pressure, and by PRP-M5 it is now 1.30 and 1.63 times. The page takes the pressure at the inlets off the pumps' work, and the code doesn't. They take 131 kW and 0.65 kg/s of peroxide here, and 133 kW and 0.66 kg/s there. The rated inlets are at 2.7 bar for the oxygen and 2.4 bar for the alcohol, and the page has 2.6 bar for both.
- **Mixture ratio** is held between 0.75 and 1.85, where the page goes up to 2. This engine's valves never bring it above 1.45.
- **Hard start.** What had gathered burns at the full ideal temperature. PRP-M7 counts it at 0.95, so the peak here is 5% too high.
- **Hidden offsets.** `Built` lacks these of PRP-M18: 5% in shutdown impulse, 3% in heat transfer and 3% in the stability index. It also lacks direction and offset of thrust, which a stand that holds the engine doesn't feel. The offsets that all engines of a type share are missing, and so are PRP-M7's spreads from one start to the next.
- **Not modeled:** the flame-out rules of PRP-M7, so a pump that runs dry or loses its suction takes the other with it and the shaft never races. PRP-M7's failed starts and its readings between tank and chamber. Chug (PRP-M9), high-frequency instability (M10), wear (M11), throttling.

## Tests

`cargo test -p sim-propulsion`. FIR-V7, V8, V14 and V15 and the comparison with the page's 412-moment run are in `helio-core/tests/first_static_firing.rs`, because they fire the whole stand. Test names start with the case they check.
