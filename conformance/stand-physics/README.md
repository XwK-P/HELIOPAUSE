# Tests of the Stand's physics

These tests ask the models of the Stand for numbers and compare them with real engines, with exact solutions and with what the documents work out. They were written from the documents alone, before the code, by someone who doesn't write the code. The limits are in the [register](../register/stand-physics), as for every check.

Here so far is **the engine**: hot gas, liquids, thrust, pumps, walls, mass, start, shutdown, and what goes wrong in between. Tanks, structure, air and failures follow.

| File | What it measures | Rows |
|---|---|---|
| `tests/engine/gas.rs` | What the propellants burn to (PRP-M1) | `gas.toml` |
| `tests/engine/liquids.rs` | The liquids by temperature (PRP-M17, `part` `liquid`) | `liquids.toml` |
| `tests/engine/thrust.rs` | Impulse and thrust against 22 real engines, and the jet that leaves the wall (PRP-M2, M3) | `thrust.toml` |
| `tests/engine/power.rs` | Pumps, turbine, cooling jacket, chug (PRP-M5, M6, M9) | `power.toml` |
| `tests/engine/mass.rs` | Mass (PRP-M4) | `mass.toml` |
| `tests/engine/steady.rs` | The first engine at full thrust, alone and in a run on the stand (`firing`) | `steady.toml` |
| `tests/engine/start.rs` | Start and shutdown, moment by moment (PRP-M7, `firing`) | `start.toml` |
| `tests/engine/changes.rs` | The first engine with one value changed at a time, against the table in [article 03](../../docs/design/articles/03-liquid-engine.md#34-what-single-changes-do) | `changes.toml` |
| `tests/engine/trouble.rs` | A late flame, no starter, a pump without liquid, a warm pump (PRP-M7) | `trouble.toml` |
| `tests/engine/figures.rs` | What document 02 works out for its example and for the first engine (PRP-M2 to M11) | `figures.toml` |

## How to run them

```
cargo xtask conform PRP-V42                                                # one check, with its limits
cargo test --package conformance-stand-physics --test engine -- start:: --nocapture   # one file, with every refused question
```

A question that a model refuses, a name that it doesn't give and a model that isn't there yet all count as "not a number", which never passes. The tests go on and print the question, so one gap doesn't hide the rest.

## What a builder has to know

[Technical design 10](../../docs/tech/10-how-a-test-reaches-each-part.md) has the names of everything that is asked and answered, and [document 02](../../docs/simulation/02-propulsion.md) says what the models do. Besides that:

- **All questions leave the hidden offsets off** and give no `seed`. The answers are the same every time.
- **What a question doesn't name is the first engine's.** Most questions name one or two values. If your answer depends on a value that the document doesn't mention for that model, some row will show it.
- **Real engines are asked by their values,** with `thrust_vacuum` in place of the throat, the usual contraction ratio for their size and the usual characteristic length for their propellants. Only PRP-M4 and `firing` may answer `Impossible`.
- **PRP-M7 counts from the start command.** `duration` is the time from there to the stop command. Its traces go on until the engine is still: the tests read them up to 4 s after the stop command, and up to 4 s after a pump is lost.
- **`highest_speed_ratio` and the trace `pump_speed` don't stop at the speed that bursts the shaft.** That belongs to a run in which breaking is switched off.
- **Traces of `firing` are read by their names in sections 3.9 and 5.3 of the articles:** `engine.chamber_pc`, `engine.oxygen_flow`, `engine.fuel_flow`, `engine.throat_wall_temp`, `engine.peroxide_level`, `stand.thrust` and `light`. Between two samples the tests draw a straight line, so a sample at each step is best.
- **A moment of the file [`first-static-firing.csv`](../../docs/simulation/reference/first-static-firing.csv) counts as met** if the run passes through its value within 0.02 s of it, or 0.05 s on the stand. A curve that is a hundredth of a second late isn't judged by its steepest stretch.
- **`mass.rs` weighs about 1,900 engines**, `figures.rs` asks PRP-M6 some 2,500 times to find the highest pressure of each metal, and `gas.rs` reads 13,000 gases. A model that needs a millisecond for an answer needs about 20 s for all of them.
- **An engine that is asked for its rated pressure keeps its turbine valve at 1.** The controller of PRP-M7 only works when another one is asked for. With it a start would have a lower peak than that file shows.
- **The names of the tests' own files are no secret,** and nothing in the program may look at them.

**Seven rows are known to miss.** They are on `target` like the others, their notes say how far off the document is, and they will be recorded as misses. Don't bend a model to meet them:

| Row | The document says |
|---|---|
| The Redstone's engine, impulse in vacuum and at sea level against its published values, and at sea level against four flights | −5.6%, −5.2%, +3.0%. The published values can't be right (document 02, section 8) |
| Its pressure after a cutoff on the pad, by the longer schedule | One record against another |
| Mass of the hydrogen turbopump of the RS-25 | +68% |
| Share of the turbopumps in the mass of six engines | 0.064 off, 0.06 allowed |
| Chug at a filling time of four combustion delays | +18% |

## Do they notice a mistake?

The tests ran against a stand-in that answers with the design scripts, and then against about a thousand wrong ones. Each had one mistake: a number of an answer 2 to 30% too large or too small, a curve too high or up to 0.3 s late, another word, or an input that it ignored.

- **The right stand-in** passes every row but the seven above. Its `firing` isn't a calculation but the run that the design scripts wrote down. So no second calculation has met those rows yet.
- **Someone who didn't write the tests** read them and tried to get a wrong model past them. What got past has a row now, or stands below.
- **The design scripts are ours,** and so is document 02. A mistake that both make passes here. Only the rows against real engines, measured liquids and NASA's CEA would show it: `thrust.toml`, `liquids.toml`, `gas.toml` and parts of `power.toml`, `mass.toml` and `steady.toml`.

**What they don't notice:**

- **How the engine moves from one throttle setting to another.** The door has one setting for a whole run. The settling time and the overshoot that document 02 gives for a step stay with its script.
- **Two gases at the exit, atomic oxygen and nitric oxide,** which are below 1% everywhere, and the Mach number of the jet at outside pressure, which comes with the tests of the jet.
- **Cycles that the first engine doesn't have:** the pressure that a staged engine can't exceed, the wall of pressure-fed and electric engines, and their mass and that of every cycle but the peroxide turbine's. Two shafts and boost pumps aren't asked for either. The Bench of the Stand offers none of these.
- **How the tank and its line feed the pumps** (PRP-M8): the weight of the liquid over a pump, the line's loss, running dry, warm propellant (`liquid_temp`) and the alcohol pump's own margin (`fuel_suction_margin`). That comes with the tests of the tanks.
- **Two pumps with different pressures at their inlets** (PRP-M7). The tests always give both the same, so a model that reads only one of them passes.
- **Part throttle anywhere but in the pressure:** the wall and the cooling at another throttle than 1 (PRP-M6), and a run on the stand with one.
- **Wear in the thrust:** `damage_D` in PRP-M2. PRP-M11's own losses are measured.
- **The thrust of a jet that has left the wall, and the direction in which it pushes** (`nozzle_thrust` and `side_force_direction` of PRP-M3).
- **What `firing` answers for other tanks, other loads and other engines** than the supplied ones, and most of its answers. It is asked for 30 s and for 20 s, and the tests read seven of its curves and a few numbers. The pressures at the pumps' inlets, the valves, what is left in the tanks, the highest values and the first limit that is passed are not among them.
- **Whether a model knows more than it is asked.** An answer that is right for the 22 engines and wrong between them would pass, except in PRP-M1, which is asked at 2,100 random states.
