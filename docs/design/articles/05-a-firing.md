# 05 An engine and two tanks on the first stand

What the player plans, what the Margin Sheet says about it, how it can break, what the traces show afterward, and what it costs. The physics of a good firing is on the simulation team's page about [the first static firing](../../simulation/missions/first-static-firing.md). The numbers come from [check_engine_and_tank.py](checks/check_engine_and_tank.py).

## 5.1 The article on the stand

An engine doesn't fire alone. The article on the stand is an assembly (GDD 2.3) of three parts with fixed names. The schema `vehicle/1` owns its own lines (5.5) and its pairs (5.2).

| Part | Family | Supplied | Id of the supplied block |
|---|---|---|---|
| `engine` | `base.liquid-engine` | block 1 | `base.stand-engine` |
| `oxygen` | `base.tank` with `lox` | block 1 | `base.stand-oxygen-tank` |
| `alcohol` | `base.tank` with `ethanol75` | block 2 | `base.stand-alcohol-tank` |

It is one Article, with one Margin Sheet, one Console and a block of its own. Changing any part starts a new block of the assembly ([technical design 06, section 7](../../tech/06-content-and-assets.md#7-content-as-text)).

```toml
# packs/base/sites/stand/stand-article.vehicle.toml
schema = "vehicle/1"
id     = "base.stand-article"

[parts]
engine  = "base.stand-engine"
oxygen  = "base.stand-oxygen-tank"
alcohol = "base.stand-alcohol-tank"

[[joints]]
from = "oxygen.outlet"
to   = "engine.oxygen_inlet"

[[joints]]
from = "alcohol.outlet"
to   = "engine.fuel_inlet"
```

- **The three blocks** are files beside their families, such as `packs/base/families/engine/stand-engine.block.toml`. They hold the defaults of 3.2, 3.3 and 3.9, and those of 4.11 and 4.8. `[sensors]` names every reading, also one with 0 sensors.
- **A block's number stands in no file,** because numbers count up in each campaign. The scenario that starts a campaign lists the blocks the agency begins with, in the order engine, oxygen tank, alcohol tank.
- **The file names no Site.** The article could go onto another stand. When it is mounted, the stand takes each free point of the article with a free point of its own of the same kind, the parts in alphabetical order. Here these are the engine's `mount` and the two `saddle` points.

Two reasons keep an assembly off a stand. Each part of it is whole, has its figures and can be built. Only this article on this stand is impossible, so the core refuses the Commit that mounts or fires it, and not the one that builds a part. A larger stand may come later.

| Reason | When | What the Bench says |
|---|---|---|
| `wrong-propellant` | An inlet of the engine has no tank, or one that holds something else | No tank here brings this engine its {propellant}. |
| `does-not-fit` | A part is larger than the stand takes (5.3), or the stand has no free point for it | The {part} is {length} m {long / across}, and this stand takes {limit} m. / This stand has no place for the {part}. |

## 5.2 Results that join engine and tank

The player can type how long a tank should last. These pairs stand in the `[solve]` table of the assembly's draft, because each needs two parts.

| Type this | Solves | Written as |
|---|---|---|
| Oxygen lasts | `oxygen.barrel_length` | `oxygen.barrel_length = "oxygen.burn_time = 90 s"` gives 1.70 m |
| Alcohol lasts | `alcohol.barrel_length` | `alcohol.barrel_length = "alcohol.burn_time = 90 s"` gives 1.76 m |

`burn_time` counts a full tank, less what stays behind when the pump starts to draw gas, at the engine's full thrust and design mixture. What stays behind is the liquid in the line and a layer over the outlet, 0.69 times the outlet's own depth scale (PRP-M8, PRP-M17): 50 kg of oxygen and 38 kg of alcohol for the supplied tanks.

## 5.3 What the first stand offers

A stand is part of a Site. It has no Margin Sheet and no Heritage of its own. The later document on Sites owns these values, and until then they are first figures. The type `base.test-stand` is written like a family, with a shape, the channels below and ranges for its values. The Site gives the values:

```toml
# packs/base/sites/stand/stand.site.toml
schema = "site/1"
id     = "base.stand"

[position]                          # to be replaced when the Sites document chooses a place
body      = "base.earth"
latitude  = "30 deg"
longitude = "-90 deg"
height    = "0 m"

[works.stand]
type   = "base.test-stand"
places = 1                          # one firing at a time

[works.stand.values]
thrust          = "250 kN"          # line thrust-on-stand
engine_length   = "2.0 m"           # does-not-fit, for these four
engine_diameter = "1.2 m"
tank_length     = "6.0 m"
tank_diameter   = "2.5 m"
electric_power  = "5 kW"            # line electric-power
deluge_flow     = "180 kg/s"        # on the deflector, while the engine runs

[stores]                            # propellants have no entry: they are delivered as the plan needs them
nitrogen = { holds = "300 kg", refilled = "0.5 d" }

[crews]                             # people, and hours of each in a day
stand    = { people = 20, each = "8 h" }
assembly = { people = 40, each = "8 h" }

[jobs.mount]                        # only when a part is new on the stand
crew     = "stand"
shortest = "1 d"
```

The other jobs of 5.7 follow in the same form, each with `crew`, `after`, `hours` and `shortest`.

**The stand's own channels.** They stay when the article leaves, so they cost nothing on the Margin Sheet.

| Control | Type | States or range | Starts at | Always on the Console | What it does |
|---|---|---|---|---|---|
| `power` | `command.switch` | `off`, `on` | `on` | | All electric power of stand and article |
| `oxygen_fill`, `alcohol_fill` | `command.switch` | `off`, `on` | `off` | yes | Fills that tank at 10 kg/s up to its planned load, then keeps it there |
| `oxygen_drain`, `alcohol_drain` | `command.switch` | `shut`, `open` | `shut` | | Lets that tank run back into the store at 10 kg/s |
| `deluge` | `command.switch` | `off`, `on` | `off` | yes | Water on the deflector |

| Reading | Type | Shown as | Full scale | Sensors | Power |
|---|---|---|---|---|---|
| `thrust` | `measure.force` | Thrust on the load cells, always on the Console | 1.25 × the stand's `thrust` | 2 | yes |
| `outside_pressure` | `measure.pressure` | Outside air pressure | 1.2 bar | 1 | yes |
| `outside_temp` | `measure.temperature` | Outside air temperature | 330 K | 1 | yes |
| `nitrogen_pressure` | `measure.pressure` | Nitrogen bottles | 250 bar | 1 | yes |
| `deluge_flow` | `measure.flow` | Water on the deflector | 1.25 × `deluge_flow` of the Site | 1 | yes |
| `nitrogen_gauge` | `measure.pressure` | Gauge on the bottles | 250 bar | 1 | **no** |
| `air_thermometer` | `measure.temperature` | Thermometer on the wall | 330 K | 1 | **no** |

All work in `live`, `coast` and `campaign`, but for `thrust` and `deluge_flow`, which work in `live`. A full set of bottles stands at 200 bar.

## 5.4 The plan

A firing is a Procedure, and the plan is the set of values it is given: the `given` lines of `base.static-fire`, the Procedure supplied with the game ([technical design 05](../../tech/05-procedures-and-mods.md)). The Bench always has a plan, and the supplied article starts with the defaults below. All of them can be accepted by going ahead (GDD 5.3).

| Value | Shown as | Default | Range | Sets |
|---|---|---|---|---|
| `duration` | Run for | 30 s | 1 to 600 s | The time from the start command to the stop command |
| `throttle` | Throttle | 1.00 | as the control | `engine.throttle` |
| `mixture_trim` | Mixture | 0 | as the control | `engine.mixture_trim` |
| `igniter_delay` | Igniter | −0.20 s | as the control | `engine.igniter_delay` |
| `oxygen_load` | Oxygen loaded | 1,560 kg | 0 to the tank's `capacity` | How far the stand fills. The figure `loaded_mass` of the oxygen tank |
| `alcohol_load` | Alcohol loaded | 1,200 kg | 0 to the tank's `capacity` | The same for alcohol |
| `oxygen_pressure` | Oxygen tank pressure | 2.4 bar | as the control | `oxygen.gas_setting` |
| `alcohol_pressure` | Alcohol tank pressure | 2.2 bar | as the control | `alcohol.gas_setting` |

- **What the supplied Procedure does:** fill both tanks with their vents open, close the vents, turn on both gas supplies, open both feed valves, turn on the water 5 s before the start, start, stop after `duration`, close the feed valves, open the vents.
- **It watches one limit.** When the chamber pressure passes 1.2 times its rated value, it stops the engine. Nothing else stops an engine by itself. The player can add rules, remove this one, or throw the switches by hand.
- **A changed design keeps the plan** of the assembly it came from. A load over the new `capacity` drops to it. An assembly that comes from no other starts with full tanks and the other defaults.
- **The load counts at ignition.** The stand tops up the oxygen until the Commit Gate, so boil-off costs nothing before it.
- **A step may change throttle and mixture during the run.** The sheet then uses the worst moment of the plan for each line.

## 5.5 Every line of the Margin Sheet

A line has an id that never changes, a value with its band, a limit where there is one, and a bar that shows how much of the limit is used. How lines behave is in [1.6](01-articles.md#16-the-margin-sheet).

In an assembly an id carries the name of its part: `engine.throat-wall`, `oxygen.relief`. Lines of the assembly itself have no part: they are summed over all parts or limited by the Site. There are 33 lines: 15 of the engine, 7 of each tank and 4 of the assembly.

The columns:

- **Supplied:** the supplied article with the plan of 5.4 on the first day, with half the width of its 99% band. "Counted" means that nothing about it is uncertain enough to show, so it has no band.
- **Used:** the share of the limit that is used, by the center and, after the arrow, by the bad edge of the band.
- **Judged:** where in the run the worst moment is looked for. "Steady" is from 3 s after the start, or after a change of throttle, until the stop command. "Whole run" is all of it, with start and stop. "End" is what is left or used up when the run is over. "Set" doesn't depend on the run.
- **Band from:** the uncertain quantities behind the band. Unless another document is named, their widths are in PRE-M2.
- **Value and limit from:** for the people who build it. The player reads the words of the table after this one.

**Mass**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `dry-mass` | engine | Dry mass | none on a stand | 224.6 ± 2.9 kg | | set | unit spread of mass | `dry_mass` |
| `dry-mass` | tank | Dry mass | none on a stand | 66.9 and 68.3 kg, weighed | | set | none after weighing | `dry_mass` |
| `instruments` | assembly | Instruments | none on a stand | 5.8 kg, counted | | set | | 0.2 kg for each sensor, first figure |

**Propellant**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `left` | tank, joined to an engine | Oxygen left at the end, Alcohol left at the end | at least 0 | 747 ± 23 and 576 ± 19 kg | 50 → 52% each | end | flow, mixture trim | The load, less what stays behind (5.2) and what the run burns |

**Power**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `pump-power` | engine | Power of the pumps | none: the turbine is sized for it | 133 ± 7 kW | | steady | flow, pump efficiency | `pump_power` |
| `electric-power` | assembly | Electric power | what the Site gives | 0.495 of 5 kW, counted | 10% | set | | 5 W for each sensor, 150 W for the controller, 200 W for valves. First figures |

**Heat**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `throat-wall` | engine | Throat wall | 1,100 K for nickel and steel, 800 K for copper | 836 ± 30 K | 67 → 71% | steady | heat into the wall | PRP-M6, counted from 293 K |
| `burnout` | engine | Heat into the throat | 0.85 of the burnout flux | 8.68 ± 0.72 of 11.04 MW/m² | 79 → 85% | steady | heat into the wall | PRP-M6 |
| `coolant-outlet` | engine | Alcohol leaving the wall | its boiling point | 350 ± 5 of 469 K | 32 → 35% | steady | heat into the wall | PRP-M6 and M17, counted from 293 K |

**Consumables**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `turbine-gas` | engine | Peroxide for the turbine | what is aboard | 19.7 ± 0.7 of 49.2 kg | 40 → 41% | end | flow, pump efficiency | `turbine_flow` over the run, `peroxide_mass` |
| `nitrogen` | assembly | Nitrogen | what the Site has | 5.1 ± 0.3 of 300 kg | 2% | end | tank pressure | 1.1 times the gas at 290 K that fills both tanks at the end (PRP-M17) |
| `boil-off` | tank | Boil-off | none: the stand tops up | 4.2 and 0 kg/min, no prediction band yet | | set | not described yet | `boil_off` |

**Dose**

No lines. The sheet says "none on this stand".

**Loads and wear**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `chamber-pressure` | engine | Highest chamber pressure | 1.2 times rated | 17.4 ± 0.4 of 19.2 bar | 91 → 93% | whole run | thrust | The start overshoots to 1.09 times rated (PRP-M7), or the spike of a late igniter (3.8) |
| `pump-speed` | engine | Highest pump speed | 1.20, 1.15 or 1.10 times rated, by build | 10,680 ± 110 of 11,930 rpm | 90% | whole run | thrust | The speed that goes with the overshoot, 1.074 times rated; 3.2 |
| `oxygen-suction` | engine, joined to a tank | Suction margin, oxygen | at least 1 | 3.71 ± 0.48 | 27 → 31% | steady | tank pressure, oxygen temperature | PRP-M8: pressure above vapor pressure at the inlet, over what the pump needs |
| `fuel-suction` | engine, joined to a tank | Suction margin, alcohol | at least 1 | 2.02 ± 0.11 | 50 → 52% | steady | tank pressure, alcohol temperature | the same |
| `chug` | engine | Lowest throttle without chugging | the lowest throttle of the plan | 0.82 ± 0.08 of 1.00 | 82 → 90% | steady | injector pressure drop | PRP-M9, a share of the rated chamber pressure |
| `tone` | engine | Tone index | 0.40 | 0.317 ± 0.070 | 79 → 97% | steady | tone index | PRP-M10. There, 5% of engines go unstable in 150 s |
| `separation` | engine | Hold on the nozzle wall | at least 1 | 3.20 ± 0.07 | 31 → 32% | steady | thrust | PRP-M3, at the lowest throttle |
| `wall-strength` | engine | Coolant's push on the throat wall | what this wall holds | 16.9 ± 0.4 of 25.1 bar | 67 → 69% | steady | heat into the wall | `wall_load`, `wall_holds` |
| `wear` | engine | Life used after this firing | 0.8 | 0.215 ± 0.20 | 27 → 52% | end | wear rate | PRP-M11: 0.2 for each start, 1/2,000 for each second at full thrust, plus what the unit has used |
| `relief` | tank | Tank pressure | the relief pressure | 2.40 ± 0.12 of 2.9 and 2.20 ± 0.11 of 2.7 bar | 83 → 87 and 81 → 86% | whole run | tank pressure | `relief_pressure` |
| `skin` | tank | Pressure on the skin, with the relief valve open | what the weaker of barrel and dome holds | 3.11 and 2.86 of 13.6 bar, counted | 23 and 21% | set | | `relief_pressure` plus the weight of the liquid; `burst_pressure` |
| `outside-pressure` | tank | Lowest pressure against outside | `crush_pressure` below outside | +139 ± 12 and +119 ± 11 kPa, against −11.2 and −10.7 | 0% | whole run | tank pressure | STR-M2 |
| `cycles` | tank | Fillings used after this one | `rated_cycles` | 7 of 6,590,000 and of 18,100,000, counted | 0% | end | | STR-M13 |
| `thrust-on-stand` | assembly | Thrust on the stand | what the Site takes | 93.8 ± 1.9 of 250 kN | 38% | steady | thrust | 5.3 |

**What a line says when the player asks about its limit.** Plain wording. None of these names a chance (GDD 5.6).

| Line | Words |
|---|---|
| `left` | Below zero the tank runs dry before the end. The flame goes out and the turbine races. |
| `electric-power`, `thrust-on-stand`, `nitrogen` | This stand gives {limit}. |
| `throat-wall` | Above this the metal loses its strength and burns through. |
| `burnout` | A little above this, a film of vapor cuts the wall off from the alcohol that cools it. |
| `coolant-outlet` | Here the alcohol would boil inside the wall. |
| `turbine-gas` | This much is aboard. When it is gone, the pumps stop. |
| `chamber-pressure` | The start may overshoot this far. The supplied Procedure stops the engine here. |
| `pump-speed` | The pumps are built for this speed and not for more. |
| `oxygen-suction`, `fuel-suction` | Below 1, bubbles form in the pump. It loses pressure and wears. |
| `chug` | The lowest throttle your plan asks for. Under {value} this engine shakes. |
| `tone` | Above this a chamber can start to ring. A ringing chamber burns through in half a second. |
| `separation` | Below 1 the jet leaves the wall of the nozzle and shakes it. |
| `wall-strength` | What a wall this thick and this hot is rated to hold. |
| `wear` | Past this, expect the bearings to go. |
| `relief` | Here the valve opens and lets the gas out. |
| `skin` | What the skin is rated to hold. |
| `outside-pressure` | This far below the outside air, the tank is crushed. |
| `cycles` | The welds are rated for this many fillings. |

- **Where the values come from.** Right after an edit, from `design`. When the new runs of the plan are done, from the run at the mean ([2.2](02-the-bench.md#22-what-a-change-does-and-how-fast)), so the sheet and the Lines never disagree.
- **Used** is value over limit for a limit from above, limit over value for a limit from below, and for `left` the share of the usable load that the run burns. For temperatures both are counted from 293 K. For `outside-pressure` it is 0 as long as the tank never falls below the outside air.
- **The closest limit** is the line with the largest "used" by its center, among all lines with a limit but three: `chamber-pressure`, `pump-speed` and `relief`. Every sound design sits near those, because every start overshoots and every tank is filled close to its valve. A line that is past its limit always comes first, whichever it is.

For the supplied plan the closest limit is `chug`: "The closest limit is chugging. Under 82% of its rated pressure this engine shakes." It is also the gentlest first experiment, because chugging shakes the engine and doesn't destroy it.

## 5.6 Every way to break it, and what is left to read

GDD 3.3 asks that the supplied engine carry enough instruments for the Why trace to reach a physical cause for each way the player can break it on the stand. These are the ways. F numbers are rows of [the failure table](../../simulation/10-failures-and-reliability.md), event numbers are types of [the event table](../../simulation/15-prediction-and-explanation.md#event-types). The last column says in how many of 20 campaigns with different seeds it has to happen.

The loads were chosen to break the strongest unit and not only the average one. A sound metal part holds between 1.0 and 1.2 times its rated strength, so a load of 1.05 times the rating would mostly teach that nothing happens.

**With one or two values of the plan,** from the first minute:

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Throttle 0.70** | `chug` 0.82 against 0.70 | F04. Thrust swings by 10%, and valves and lines wear ten times as fast. The engine survives | The lowest and highest values of `chamber_pc`, `oxygen_manifold` and `fuel_manifold` part by 10%, `vibration` gains a tone at 214 Hz | command 32, limit crossed 3 (injector pressure drop) | 20 |
| **Run 70 s with the supplied load** | `oxygen.left` −269 kg, `alcohol.left` −206 kg | Both tanks are dry after 59 s. The flame goes out, the turbine keeps its gas and loses its load, and passes 1.2 times rated speed in about 0.1 s. F03 | `level` at its lowest, `chamber_pc` and both flows fall, `pump_speed` jumps | planning decision 44 (the duration), runs out 8, limit crossed 3 (speed), part fails 4 | 20 |
| **Load 800 kg of alcohol, run 45 s** | `alcohol.left` −118 kg | The same after 39 s, with the alcohol first. The wall doesn't burn through, because the flame goes out with its coolant | The same, for one tank | planning decision 44 (the load), then the same | 20 |
| **Igniter 0.12 s late** | `chamber-pressure` 38.5 of 19.2 bar | F07. The spike of 2.4 times rated pressure bursts the chamber, rated for 1.8. No warning | `chamber_pc` spikes at the start, `oxygen_valve` and `fuel_valve` show the order of events | command 32, engine starts with a spike 1, part fails 4, explosion 9 | 20 |
| **Oxygen tank at 1.05 bar** | `oxygen-suction` 0.56 | The pump draws bubbles from the start, loses pressure and wears. In some units the margin falls under 0.4, and the pump races (F03) | `oxygen.gas_pressure` low, `oxygen_inlet` under its limit, `oxygen_pump_outlet` and thrust sag | command 32, limit crossed 3 (inlet pressure), and 4 if it races | 19 for event 3 |

**With a switch during the count or the run.** The sheet shows these only if the Procedure throws the switch. By hand, nothing warns.

| Do this | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|
| **Turn off the alcohol tank's gas supply at ignition** | The gas space grows and its pressure falls. After 7.5 s the pump draws bubbles, after 10 s the outside air crushes the tank. F20 | `alcohol.gas_pressure`, and `gas_gauge` even without power | command 32, tank pressure leaves its range 6, buckles 10 | 20 |
| **Shut a feed valve during the run** | The line still holds liquid for 1 s. Then the same as a dry tank. F03 | `oxygen_inlet` and `oxygen_flow` fall while `level` stands still | command 32, runs out 8, limit crossed 3 (speed), part fails 4 | 20 |
| **Open the oxygen vent during the run** | The tank falls to the outside pressure, and the pump draws bubbles | `oxygen.gas_pressure`, `vent_position`, `oxygen_inlet` | command 32, tank pressure 6, limit crossed 3 (inlet pressure) | 19 for event 3 |
| **Drain a tank with its vent shut and its gas off** | The outside air crushes it. F20 | `gas_pressure`, `gas_gauge`, `level` | command 32, tank pressure 6, buckles 10 | 20 |

**With many firings of one engine:**

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Fire the same engine again and again, 30 s each** | `wear` passes 0.8 at the fourth firing | F01, a worn bearing. The line is a warning and not a sentence: 1 unit in 100 is gone by the fourth firing, half by the 13th or 14th, nearly all by the 20th | `vibration` rises to five times its usual level over the last tenth of the bearing's life, `turbine_temp` rises | engine stops 2, each firing with its share, limit crossed 3 (life used), part fails 4 | 17 within 20 firings |

**With a new design,** each with the plan of 5.4 or the pressure named:

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Holes of 2.5 mm** | `tone` 0.63 of 0.40 | F05. The chamber rings at 1,545 Hz, and the wall is gone in half a second. A third of the engines get through 30 s | `vibration` at ten times its usual level | design decision 44, instability 5, part fails 4 | 8 within 30 s |
| **A wall of steel** | `throat-wall` 1,161 of 1,100 K | F06. Burns through some ten seconds after the first sign | `throat_wall_temp` over its limit, then `chamber_pc` falls | design decision 44, limit crossed 3 (wall temperature), part fails 4 | 18 within 30 s |
| **A wall of 1.2 mm** | `wall-strength` 16.9 of 13.6 bar | F06. The coolant pushes the wall in at the start | `fuel_pump_outlet` less `chamber_pc` gives the pressure on the wall, then `coolant_temp` and `chamber_pc` fall | design decision 44, load passes strength 10, part fails 4 | 20 |
| **A bell with area ratio 12** | `separation` 0.89 | F09. The jet leaves the wall, shakes the nozzle and breaks it within half a second | `vibration` doubles, `thrust` | design decision 44, limit crossed 3 (separation), part fails 4 | 20 |
| **An alcohol tank with a barrel of 1.6 mm and a relief valve at 17 bar, set to 16.5** | `alcohol.skin` 17.2 of 13.6 bar | F19. The barrel opens on the way up. The average one holds 14.8 bar, the strongest 16.2 | `gas_pressure`, and `shell_strain` if fitted | design decision 44, command 32, tank pressure 6, load passes strength 10, explosion 9 | 20 |

- **A unit can also fail for a flaw of its own** (FLR-M6), such as a blocked passage. Its trace ends at "a flaw in this unit's {part}", when a reading or an opened part shows it.
- **Every chain here works with the 21 sensors and two tanks as supplied.** Take a sensor off, and the chain can stop where that sensor would have spoken. The Why trace then says "unknown beyond this point" and names the reading that would have shown it (GDD 5.10). Not every sensor leaves such a gap: a second reading or the wreck itself often shows the same. 6.1 names the pairs that a test has to try.
- **The wreck is evidence too,** once `inspect` is done (5.7). Before that, the trace shows only what the instruments recorded.
- **None of these is locked, hidden or warned away.** The line is past its limit, the Bench says so, and the player goes ahead with one more action ([2.5](02-the-bench.md#25-four-answers)).
- **A mistake costs a unit and days, never the campaign.** Four engines are on hand at the start, and more can be built.

## 5.7 What a firing costs

Jobs run one after another, in the order of this table. A job takes its hours divided by the crew's hours per day, but not less than its shortest time. Site hours are first figures. Those of the parts come from 3.10 and 4.9.

| Job | From | Site | Engine | Tanks | Together | Shortest | Days |
|---|---|---|---|---|---|---|---|
| `mount` | `work.mount` | | 120 h | 80 h each | only for a part that is new on the stand | 1 day | |
| `check_out` | `work.firing` | 60 h | 84 h | 32 h | 176 h | 1 day | 1.1 |
| `load` | `work.firing` | 20 h | | 27.6 h | 48 h | 0.5 day | 0.5 |
| `count` | `work.firing` | 160 h | | | 160 h | 0.5 day | 1.0 |
| **The firing** | | | | | | | |
| `make_safe` | `work.turnaround` | 20 h | | 27.6 h | 48 h | 0.5 day | 0.5 |
| `read_data` | `work.turnaround` | 20 h | 42 h | 16 h | 78 h | 0.5 day | 0.5 |
| `inspect` | `work.turnaround` | 60 h | 27.8 h | 70 h | 158 h | 1 day | 1.0 |
| `refit` | `work.turnaround` | | 60 h | | 60 h | 0.5 day | 0.5 |
| **Total** | | | | | **727 h** | | **5.1** |

So the supplied article is ready to fire 2.6 days after the plan is made, and the stand is free again 2.5 days after the fire. With another engine it is 847 hours and 6.1 days.

One firing in five to six days is a brisk pace for the time. The Army's Redstone team ran [362 static tests in about eight years](https://en.wikipedia.org/wiki/Redstone_Test_Stand) on its first stand, about one every eight days.

**If it breaks,** the Site adds a job `repair` after `inspect`. The worst thing on the record decides which:

| What happened | Failures of 5.6 | Lost | `repair` | Days |
|---|---|---|---|---|
| It stayed inside the engine | F01, F03, F05, F06, F09 | The engine | 320 h, at least 2 days | 2 |
| A tank was crushed | F20 | That tank | 320 h, at least 2 days | 2 |
| Something exploded, or a tank burst | F07, F19, and any other that ends in an explosion (event 9) | All three units | 3,000 h, at least 14 days | 19 |

- `make_safe`, `read_data` and `inspect` run as planned, because the wreck is where the answers are. `refit` falls away when the engine is lost.
- Replacements are built in the assembly building while the stand is repaired. A pair of tanks takes 1,909 hours, 6 days.
- [One stand of the 1950s was firing again 21 days after an explosion](https://enginehistory.org/Rockets/hjohnstone.shtml).

**Everything planned is known before the Commit** and is charged exactly as shown. The repair isn't in the bill, because nobody plans one. One line under the bill names it: "If it breaks: 2 days of repair, 19 after an explosion." A test can't be made cheaper by leaving out a job. It is cheaper with fewer sensors, smaller loads and smaller parts, and each of these has its price.

## 5.8 One change worked through

The player types 20 bar in place of 16 and sets the wall to `auto`. The left column is the next unit of block 1, the right one the first unit of the new block.

| | Before | After |
|---|---|---|
| Thrust at sea level | 93.8 kN, ±2.0% | 122.1 kN, ±3.1% |
| Specific impulse at sea level | 209.6 s, ±1.6% | 217.9 s, ±2.0% |
| Dry mass | 225 kg | 258 kg |
| Wall | 2.5 mm, 836 K | 3.1 mm, 975 K |
| `throat-wall` used | 67% | 85% |
| `burnout` used | 79% | 86% |
| `tone` used | 79% | 88%, may pass its limit |
| `chug` | 0.82 | 0.78 |
| Oxygen left after 30 s | 747 kg | 554 kg |
| The supplied load lasts | 59 s | 47 s |
| Closest limit | `chug` | `tone` |
| Touched | | all five subsystems, because chamber pressure touches all |
| Work to build one | 4,893 h, 15 days | 5,220 h, and 3,721 h for drawings and tools: 28 days |
| Then to the first firing | 2.6 days | 3.6 days, with the change of engine |
| Band of thrust after one firing: this unit, the next one | ±0.7%, ±2.0% | ±0.7%, ±2.4% |

What the player can read from it: four more bars give 30% more thrust and cost the wall more than half of its margin. The design is untested and its band wider, but one firing makes this unit as well known as the old one. That firing is a month away.

The bands are 2.58 standard deviations to either side, which holds 99 of 100 numbers. The bands of traces are wider (PRE-M6). The likeness of the two designs is counted with their thrust in vacuum (PRE-M1).

## 5.9 What the agency knows on the first day

The Bench needs this to draw its first bands. The numbers come from PRE-M1 to M3, and the campaign document may change the history but not the arithmetic.

- **Heritage of engine block 1:** units 1 to 6, each fired once for 30 s at full thrust on this stand, and gone since. That puts the 99% band of a unit that has never been fired at ±2.04% in thrust and ±1.62% in specific impulse.
- **Heritage of the two tanks:** oxygen tank number 1 and alcohol tank number 2 served all six firings, so each has been filled six times. Both have been weighed.
- **On hand:** four units of engine block 1, serial numbers 7 to 10, never fired. Number 7 is on the stand, the others are in the assembly building. The two tanks are on the stand.
- **The first firing** brings number 7 to ±0.72% and ±0.99%. The next unit is still at ±2.02% and ±1.61%, because units differ.

So the first firing visibly narrows the band of this engine. Firing it a second time teaches little: ±0.72% becomes ±0.68%. From the fifth firing on it teaches nothing new. The Bench says all of this before the player spends five days ([2.6](02-the-bench.md#26-what-a-test-would-teach)).

## 5.10 The first quarter of an hour

The campaign document owns the first session. This document has to make these moments possible:

| Moment | What the Bench or the stand needs |
|---|---|
| Minute 4, the first firing | The defaults of 5.4 fire without a field to fill in, and nothing is past a limit |
| Straight after, the Bench opens | It shows the article that just fired, with the bands that just narrowed marked, and the closest limit named |
| The second firing, "find where it breaks": the first explained failure | One value of the plan is freed, and the player makes the Call on when the engine will fail (CAM 2.5). The surest is `duration`. At 70 s the sheet says that both tanks run dry, the Lines show when, and 20 of 20 engines break about 59 s after ignition. The Why trace runs from the planned duration to the broken pump, complete with the supplied sensors. The late igniter does the same in a second, with a bang |
| Or a gentler one | The head of the sheet names chugging. The throttle at 0.70 takes it past its limit. The engine shakes and lives, and the trace names the cause |
| The first change to a design | One dragged dimension changes the thrust, the sheet and the days at once |

The days between these firings pass at warp, so both fit into the quarter of an hour (GDD 8.4). Every row of the first table in 5.6 is one or two values away. The dry tanks cost an engine and 2 days of repair, and the bang costs all three units and 19 days.
