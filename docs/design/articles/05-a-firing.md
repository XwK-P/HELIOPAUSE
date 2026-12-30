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
- **A joint says what is connected, not where it stands.** The stand's points say where: the engine hangs in the frame, and the two tanks stand on the deck 3 m apart, each at the height that puts the lower end of its line level with the inlet it feeds. A level pipe is drawn from there to the inlet (4.10).

Three reasons keep an assembly off a stand. Each part of it is whole, has its figures and can be built, if a bay takes it (7.7). Only this article on this stand is impossible, so the core refuses the Commit that mounts it and starts the count, and not the one that builds a part. A larger stand may come later.

| Reason | When | What the Bench says |
|---|---|---|
| `wrong-propellant` | An inlet of the engine has no tank, or one that holds something else | No tank here brings this engine its {propellant}. |
| `does-not-fit` | A part is larger than the stand takes (5.3), or the stand has no free point for it | The {part} is {length} m {long / across}, and this stand takes {limit} m. / This stand has no place for the {part}. |
| `too-strong` | The figure `thrust` of the engine is above the stand's `thrust` | This engine pushes with {thrust} kN, and this stand holds {limit} kN. |

- **What is compared with the stand's sizes:** of an engine the figures `length` and the larger of `chamber_diameter` and `exit_diameter`, of a tank `length` and `diameter`. Lines, mounts and walls don't count.
- **The stand bears a tenth more than its rating.** So a throttle of 1.07 or the overshoot of a start breaks nothing, even with an engine that is just strong enough for it.

## 5.2 Results that join engine and tank

The player can type how long a tank should last. These pairs stand in the `[solve]` table of the assembly's draft, because each needs two parts.

| Type this | Solves | Written as |
|---|---|---|
| Oxygen lasts | `oxygen.barrel_length` | `oxygen.barrel_length = "oxygen.burn_time = 90 s"` gives 1.70 m |
| Alcohol lasts | `alcohol.barrel_length` | `alcohol.barrel_length = "alcohol.burn_time = 90 s"` gives 1.76 m |

`burn_time` counts a full tank, less what stays behind when the pump starts to draw gas, at the engine's full thrust and design mixture. What stays behind is the liquid in the line and a layer over the outlet, 0.69 times the outlet's own depth scale (PRP-M8, PRP-M17): 50 kg of oxygen and 38 kg of alcohol for the supplied tanks.

## 5.3 What the first stand offers

A stand is part of a Site. It has no Margin Sheet and no Heritage of its own. The later document on Sites owns these values, and until then they are first figures. Its type is `base.test-stand`, in the file `packs/base/sites/stand/test-stand.work.toml` with the schema `work.test-stand/1`. It is written like a family, with parameters, a shape, points to attach to and channels, but without subsystems and without work.

| Value | Shown as | Range | Step | The first stand |
|---|---|---|---|---|
| `thrust` | Holds a thrust of | 10 to 10,000 kN | 1 kN | 250 kN |
| `engine_length`, `engine_diameter` | Longest engine, widest engine | 0.5 to 20.0 m, 0.3 to 10.0 m | 0.1 m | 2.0 m, 1.2 m |
| `tank_length`, `tank_diameter` | Longest tank, widest tank | 1.0 to 60.0 m, 0.3 to 12.0 m | 0.1 m | 6.0 m, 2.5 m |
| `electric_power` | Electric power | 0.5 to 1,000.0 kW | 0.1 kW | 5.0 kW |
| `deluge_flow` | Water on the deflector | 0 to 10,000 kg/s | 1 kg/s | 180 kg/s |
| `fill_flow` | Filling and draining | 1 to 1,000 kg/s | 1 kg/s | 10 kg/s |
| `bottle_pressure` | Nitrogen bottles when full | 50 to 400 bar | 1 bar | 200 bar |
| `gas_flow` | Most nitrogen into one tank | 0.1 to 10.0 kg/s | 0.1 kg/s | 0.3 kg/s |

**Its shape** is the tower, deck, deflector and trench that are built for the night scene (`StandLayout` in `crates/helio-shape`). **Its points** are `engine_frame`, of the kind `thrust`, under the deck, and `saddle_1` and `saddle_2`, of the kind `tank`, on it. The frame stays where it is, so a longer engine ends closer to the deflector. With the supplied one, 4.3 m are free.

The Site gives the values, and the default of each is the first stand's:

```toml
# packs/base/sites/stand/stand.site.toml
schema = "site/1"
id     = "base.stand"

[position]                          # SIT 3.1
body      = "base.earth"
latitude  = "28.47 deg"
longitude = "-80.58 deg"
height    = "3 m"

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
fill_flow       = "10 kg/s"
bottle_pressure = "200 bar"
gas_flow        = "0.3 kg/s"

[stores]                            # no propellants: this stand always has enough oxygen and alcohol
nitrogen = { holds = "300 kg", refilled = "0.5 d" }

[crews]                             # people, and hours of each in a day
stand = { people = 20, each = "8 h" }

[jobs.mount]                        # only when a part is new on the stand
crew     = "stand"
shortest = "1 d"

[jobs.make_safe]
crew     = "stand"
after    = "firing"
hours    = "20 h"
shortest = "0.5 d"
```

The other jobs of 5.7 follow in the same form. `hours` is what the Site itself adds, and 0 if left out. `after` names the job before, or `firing`, and is left out where nothing comes before.

**The assembly building** is a Site of its own (GDD 11.2, CAM 2.7), in `packs/base/sites/stand/assembly-building.site.toml`, 2 km north of it:

```toml
schema = "site/1"
id     = "base.assembly-building"

[position]                          # SIT 3.1
body      = "base.earth"
latitude  = "28.49 deg"
longitude = "-80.58 deg"
height    = "3 m"

[crews]
assembly  = { people = 40, each = "8 h" }
fitters   = { people = 40, each = "8 h" }    # so that a sensor doesn't wait behind a build
designers = { people = 20, each = "8 h" }    # they do the Studies of a campaign (SIT 7.1)
builders  = { people = 40, each = "8 h" }    # they found Sites and change them (SIT 8.1)

[jobs.build]                        # one unit at a time
crew     = "assembly"

[jobs.fit_sensor]                   # on a finished unit (1.4)
crew     = "fitters"
shortest = "0.5 d"

[jobs.inspect]                      # what came back from a flight: this and the next three (SIT 3.5)
crew     = "fitters"
shortest = "1 d"

[jobs.teardown]                     # 10.3
crew     = "fitters"
shortest = "1 d"

[jobs.overhaul]                     # 10.4
crew     = "fitters"
shortest = "2 d"

[jobs.refit]                        # 10.4
crew     = "fitters"
shortest = "0.5 d"
```

**What its bay takes** is a part up to 20 m high and 2.5 m across. Nothing asks for that before release 1, when larger bays can be founded and a part goes to one that takes it (7.7, SIT 5.4). From then on the file has these lines too:

```toml
[works.bay]
type   = "base.assembly-bay"        # two values and no channels
places = 1

[works.bay.values]
height   = "20 m"
diameter = "2.5 m"
```

**The stand's own channels.** They stay when the article leaves, so they cost nothing on the Margin Sheet.

| Control | Shown as | Type | States or range | Starts at | Always on the Console | What it does |
|---|---|---|---|---|---|---|
| `power` | Power | `command.switch` | `off`, `on` | `on` | | All electric power of stand and article. What stops without it is in 1.8 and 3.8. Only this switch itself works without power |
| `oxygen_load`, `alcohol_load` | Fill oxygen to, Fill alcohol to | `command.setting` | 0 to 5,000,000 kg in steps of 1 kg, and never over the `capacity` of the tank that stands here | that `capacity`, rounded down to a whole step | | How far the fill switch fills that tank |
| `oxygen_fill`, `alcohol_fill` | Fill oxygen, Fill alcohol | `command.switch` | `off`, `on` | `off` | yes | Fills that tank with `fill_flow` up to `oxygen_load` or `alcohol_load`, then keeps it there |
| `oxygen_drain`, `alcohol_drain` | Drain oxygen, Drain alcohol | `command.switch` | `shut`, `open` | `shut` | | Lets that tank run back to the stand's own storage with `fill_flow` |
| `deluge` | Water | `command.switch` | `off`, `on` | `off` | yes | Water on the deflector |

| Reading | Type | Shown as | Full scale | Sensors | Power |
|---|---|---|---|---|---|
| `thrust` | `measure.force` | Thrust on the load cells, always on the Console | 1.25 × the stand's `thrust` | 2 | yes |
| `outside_pressure` | `measure.pressure` | Outside air pressure | 1.2 bar | 1 | yes |
| `outside_temp` | `measure.temperature` | Outside air temperature | 330 K | 1 | yes |
| `nitrogen_pressure` | `measure.pressure` | Nitrogen bottles | 1.25 × `bottle_pressure` | 1 | yes |
| `deluge_flow` | `measure.flow` | Water on the deflector | 1.25 × `deluge_flow` of the Site | 1 | yes |
| `nitrogen_gauge` | `measure.pressure` | Gauge on the bottles | 1.25 × `bottle_pressure` | 1 | **no** |
| `air_thermometer` | `measure.temperature` | Thermometer on the wall | 330 K | 1 | **no** |

The stand's type is another file than the tank and can't name its capacity. So the file has the range and no `default`, and the schema `work.test-stand/1` holds the rest: a load ends at the capacity of its tank, rounded down to a whole step, and starts there when the tank is mounted ([technical design 06](../../tech/06-content-and-assets.md), section 7.2). 5,000,000 kg is just over what the largest tank of 4.3 holds.

All work in `live`, `coast` and `campaign`, but for `thrust` and `deluge_flow`, which work in `live`. A stand has no block that could keep a chosen number of sensors, so in the file fewest, most and fitted are the same number.

## 5.4 The plan

A firing is a Procedure, and the plan is the set of values it is given: the `given` lines of `base.static-fire`, the Procedure supplied with the game ([technical design 05](../../tech/05-procedures-and-mods.md)). The Bench always has a plan, and the supplied article starts with the defaults below. All of them can be accepted by going ahead (GDD 5.3).

A `given` line holds no range. The schema `vehicle/1` fixes that of the first value and ends the two loads at the capacity of their tanks. The others have the range of their control.

| Value | Shown as | Default | Range | Sets |
|---|---|---|---|---|
| `duration` | Run for | 30 s | 1 to 600 s | The time from the start command to the stop command |
| `throttle` | Throttle | 1.00 | as the control | `engine.throttle` |
| `mixture_trim` | Mixture | 0 | as the control | `engine.mixture_trim` |
| `igniter_delay` | Igniter | −0.20 s | as the control | `engine.igniter_delay` |
| `oxygen_load` | Oxygen loaded | 1,560 kg | 0 to the tank's `capacity` | `stand.oxygen_load`. Also the figure `loaded_mass` of the oxygen tank, which the Bench needs before anything runs |
| `alcohol_load` | Alcohol loaded | 1,200 kg | 0 to the tank's `capacity` | The same for alcohol |
| `oxygen_pressure` | Oxygen tank pressure | 2.4 bar | as the control | `oxygen.gas_setting` |
| `alcohol_pressure` | Alcohol tank pressure | 2.2 bar | as the control | `alcohol.gas_setting` |

- **Two Commits stand on the Console.** The first, "Start the count", fixes the plan and books `check_out`, `load` and `count` (5.7), and `mount` before them if a part isn't on the stand yet. The second is the Commit Gate at the end of the count, and it fires. A no-go there drains the tanks and costs `make_safe` besides what has been done.
- **Both are gates one can go back to.** After a loss the player may return to the second, where the plan stands, or to the first, where it can be changed (REC 1.2).
- **The run begins when `count` is done,** and the tanks fill then. On the first day these jobs lie behind the player, and the gate opens 155 s after the campaign does.
- **What the supplied Procedure does:** it sets the controls to the plan. It opens the oxygen feed valve, which cools the pump (3.8), fills both tanks with their vents open, and waits at the gate, 120 s after the valve opened at the earliest. After the go it counts ten seconds: water at −5 s, vents shut and both gas supplies on at −3 s, the alcohol feed valve open at −2 s, start at 0. It stops the engine after `duration`. When the flow has ended, it closes the feed valves, turns off gas and water, and opens the vents. The [design of Procedures](../procedures/02-the-static-fire.md) has the whole text.
- **The gate needs,** as first figures, both `level` readings within 0.01 of the planned load, and `nitrogen_pressure` over 150 bar. A line past its limit doesn't close it. The panel names the line (GDD 5.7).
- **It watches one limit.** When the chamber pressure passes 1.2 times its rated value, it stops the engine. With power, nothing else stops an engine by itself. The player can add rules, remove this one, or throw the switches by hand.
- **A changed design keeps the plan** of the assembly it came from. A load over the new `capacity` drops to it. An assembly that comes from no other starts with full tanks and the other defaults.
- **The load counts at ignition.** The stand tops up the oxygen until the Commit Gate, so boil-off costs nothing before it.
- **The Why trace can end at the plan.** The first Commit logs one event 44 for each value of the plan that differs from its default.
- **A step may change throttle and mixture during the run.** The sheet then uses the worst moment of the plan for each line.

## 5.5 Every line of the Margin Sheet

A line has an id that never changes, a value with its band, a limit where there is one, and a bar that shows how much of the limit is used. How lines behave is in [1.6](01-articles.md#16-the-margin-sheet).

In an assembly an id carries the name of its part: `engine.throat-wall`, `oxygen.relief`. Lines of the assembly itself have no part: they are summed over all parts or limited by the Site. There are 33 lines: 15 of the engine, 7 of each tank and 4 of the assembly.

The columns:

- **Supplied:** the supplied article with the plan of 5.4 on the first day, with half the width of its 99% band. "Counted" means that nothing about it is uncertain enough to show, so it has no band.
- **Used:** the share of the limit that is used, by the center and, after the arrow, by the bad edge of the band.
- **Judged:** where in the run the worst moment is looked for. "Steady" is from 3 s after the start, or after a change of throttle, until the stop command. "Whole run" is from the start command until the stop command, and for the chamber's pressure and the pumps until the engine is still. "End" is when all flow has stopped. "Set" doesn't depend on the run. When a tank is dry before the stop, every line but `left` is judged only up to that moment.
- **Band from:** the uncertain quantities behind the band. Unless another document is named, their widths are in PRE-M2.
- **Value and limit from:** for the people who build it. The player reads the words of the table after this one.

**Mass**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `dry-mass` | engine | Dry mass | none on a stand | 234.1 kg, weighed | | set | none after weighing (4.5) | `dry_mass` |
| `dry-mass` | tank | Dry mass | none on a stand | 66.9 and 68.3 kg, weighed | | set | none after weighing | `dry_mass` |
| `instruments` | assembly | Instruments | none on a stand | 5.8 kg, counted | | set | | 0.2 kg for each sensor, first figure |

**Propellant**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `left` | tank, joined to an engine | Oxygen left at the end, Alcohol left at the end | at least 0 | 747 ± 23 and 576 ± 19 kg | 50 → 52% each | end | flow, mixture trim | The load, less what stays behind (5.2) and what the plan asks for: see below the tables |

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
| `turbine-gas` | engine | Peroxide for the turbine | what is aboard | 19.7 ± 1.0 of 49.2 kg | 40 → 42% | end | flow, pump efficiency | `turbine_flow` over the run, `peroxide_mass` |
| `nitrogen` | assembly | Nitrogen | what the Site has | 5.13 ± 0.26 of 300 kg | 2% | end | tank pressure | 1.1 times the gas at 290 K that fills both tanks at the end (PRP-M17) |
| `boil-off` | tank | Boil-off | none: the stand tops up | 70 and 0 g/s, no prediction band yet | | set | not described yet | `boil_off` |

**Dose**

No lines. The sheet says "none on this stand".

**Loads and wear**

| Line | Part | Shown as | Limit | Supplied | Used | Judged | Band from | Value and limit from |
|---|---|---|---|---|---|---|---|---|
| `chamber-pressure` | engine | Highest chamber pressure | 1.2 times rated | 17.44 ± 0.36 of 19.2 bar | 91 → 93% | whole run | thrust | The start overshoots to 1.09 times rated (PRP-M7), or the spike of a late igniter (3.8) |
| `pump-speed` | engine | Highest pump speed | 1.20, 1.15 or 1.10 times rated, by build | 10,630 ± 170 of 11,930 rpm | 89 → 90% | whole run | thrust | The speed that goes with the overshoot, 1.069 times rated; 3.2 |
| `oxygen-suction` | engine, joined to a tank | Suction margin, oxygen | at least 1 | 3.71 ± 0.48 | 27 → 31% | steady | tank pressure, oxygen temperature | PRP-M8: pressure above vapor pressure at the inlet, over what the pump needs |
| `fuel-suction` | engine, joined to a tank | Suction margin, alcohol | at least 1 | 2.02 ± 0.11 | 50 → 52% | steady | tank pressure, alcohol temperature | the same |
| `chug` | engine | Lowest throttle without chugging | the lowest throttle of the plan | 0.83 ± 0.08 of 1.00 | 83 → 91% | steady | injector pressure drop | PRP-M9, a share of the rated chamber pressure |
| `tone` | engine | Tone index | 0.40 | 0.313 ± 0.069 | 78 → 96% | steady | tone index | PRP-M10. There, 5% of engines go unstable in 150 s |
| `separation` | engine | Hold on the nozzle wall | at least 1 | 3.20 ± 0.07 | 31 → 32% | steady | thrust | PRP-M3, at the lowest throttle |
| `wall-strength` | engine | Coolant's push on the throat wall | what this wall holds | 16.9 ± 0.4 of 25.1 bar | 67 → 69% | steady | heat into the wall | `wall_load`, `wall_holds` |
| `wear` | engine | Wear after this firing, in rated lives | 0.8 | 0.215 ± 0.20 | 27 → 52% | end | wear rate | PRP-M11: 0.2 for each start, 1/2,000 for each second at full thrust, plus what the unit has used |
| `relief` | tank | Tank pressure | the relief pressure | 2.40 ± 0.12 of 2.9 and 2.20 ± 0.11 of 2.7 bar | 83 → 87 and 81 → 86% | whole run | tank pressure | `relief_pressure` |
| `skin` | tank | Pressure on the skin, with the relief valve open | what the weaker of barrel and dome holds | 3.11 and 2.86 of 13.6 bar, counted | 23 and 21% | set | | `relief_pressure` plus the weight of the liquid; `burst_pressure` |
| `outside-pressure` | tank | Tank above the outside air | `crush_pressure` below it | 1.39 ± 0.12 and 1.19 ± 0.11 bar, against −0.112 and −0.107 | 0% | whole run | tank pressure | STR-M6 |
| `cycles` | tank | Fillings used after this one | `rated_cycles` | 7 of 6,590,000 and of 18,100,000, counted | 0% | end | | STR-M13 |
| `thrust-on-stand` | assembly | Thrust on the stand | what the Site takes | 93.8 ± 1.9 of 250 kN | 38% | steady | thrust | 5.3 |

**What a line says when the player asks about its limit.** Plain wording. None of these names a chance (GDD 5.6).

| Line | Words |
|---|---|
| `left` | Below zero the tank runs dry before the end. The flame goes out and the turbine races. |
| `electric-power`, `nitrogen` | This stand gives {limit}. |
| `thrust-on-stand` | This stand is built to hold {limit}. |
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
| `wear` | The bearings are rated for 1, and the limit stands a little before it. A bearing can run on past this. Near its end it shakes, and the vibration shows it. |
| `relief` | Here the valve opens and lets the gas out. |
| `skin` | What the skin is rated to hold. |
| `outside-pressure` | This far below the outside air, the tank is crushed. |
| `cycles` | The welds are rated for this many fillings. |

- **Where the values come from.** Right after an edit, from `design`, which runs nothing. It counts from the start to the stop, and if a tank is dry before that, to that moment. Only `left` counts on. The flow is the rated one times the throttle, and a mixture trim shifts the same total between oxygen and alcohol. The thrust in vacuum goes with the flow, less the outside air's push on the exit, so 0.70 of the pressure gives 60.1 kN and not 65.6. A suction margin is the lowest of the run with the pump at rated speed and flow. These are the numbers in this document. When the new runs of the plan are done, from the run at the mean ([2.2](02-the-bench.md#22-what-a-change-does-and-how-fast)), so the sheet and the Lines never disagree. `wear` and `cycles` start from what the unit has used already, or from 0 without a unit.
- **A flaw that the inspection has found lowers a limit** on the sheet of that unit alone: weak pumps `pump-speed`, a weak cooled wall `wall-strength`, a weak chamber `chamber-pressure`, a weak shell of a tank `skin` and `outside-pressure`. A shortened life lowers the limit of `wear` or `cycles`. The sheet then says beside the limit "lowered by the finding of {date}" ([PRE-M3](../../simulation/15-prediction-and-explanation.md)).
- **`left` can fall below zero,** also after the runs. When a tank is dry before the stop, its flow just before that goes on counting until the planned stop. On the screen a negative number reads "Oxygen: short by 269 kg. Dry 59 s after the start."
- **Pump power and peroxide** move by 1.7% for each 1% of flow, so their bands are wider than that of the flow.
- **Used** is value over limit for a limit from above, limit over value for a limit from below, and for `left` the share of the usable load that the plan asks for. For temperatures both are counted from 293 K. For `outside-pressure` it is 0 as long as the tank never falls below the outside air. A value of 0 or less under a limit from below, or a load smaller than what stays behind, counts as more than any number: the bar runs to its end, and the line comes first among those past their limit.
- **The closest limit,** as the head of the sheet names it: while a line is past its limit, the worst line of [2.5](02-the-bench.md#25-four-answers). Otherwise, among the lines that may pass their limit, the one that has used most by the bad edge of its band. Otherwise the one that has used most by its center.
- **Three lines with a limit are never named as the closest,** because every sound design sits near them. Beside their bars it says why. For `chamber-pressure` and `pump-speed`: "Every start comes this close." For `relief`: "Set this close on purpose." Past their limit they are named like any other.

For the supplied plan the closest limit is `chug`: "The closest limit is chugging. Under 83% of its rated pressure this engine shakes." For every other line the sentence is "The closest limit is {shown as}: {value} of {limit}." Chugging is also the gentlest first experiment, because it shakes the engine and doesn't destroy it.

**Other plans, designs and units.** What the sheet says with the supplied article and plan, but for what the row names. Every other line stays within its limit. BEN-24 goes by this table.

| With this | The sheet says | Past its limit |
|---|---|---|
| Throttle 0.70 | `chug` 0.83 of 0.70, `separation` 2.24, `thrust-on-stand` 60.1 kN, `oxygen.left` 976 and `alcohol.left` 751 kg | `chug` |
| Mixture trim 0.10, for 50 s | `oxygen.left` 187 and `alcohol.left` 237 kg. Without the trim it would be 239 and 185 | none |
| 20 s, with the tanks at 2.7 and 2.6 bar | `oxygen.left` 1,002 and `alcohol.left` 771 kg, `oxygen.relief` 2.70 of 2.9 and `alcohol.relief` 2.60 of 2.7 bar, `oxygen.outside-pressure` 1.69 and `alcohol.outside-pressure` 1.59 bar, `nitrogen` 4.38 and `turbine-gas` 13.1 kg | none |
| 80 s | `oxygen.left` −523 and `alcohol.left` −402 kg. Both tanks are dry after 59 s, so `turbine-gas` is 39.0 kg and `wear` 0.230 | both `left` |
| 30 kg of alcohol, less than the 38 kg that stay behind | `alcohol.left` −594.5 kg | `alcohol.left` |
| No alcohol, for 600 s | `oxygen.left` −13,738 and `alcohol.left` −11,767 kg. The oxygen asked for is ten times the load, and still `alcohol.left` comes first, because it has no load to count with | both `left` |
| Oxygen tank at 1.05 bar, with an outlet of 70 mm | `oxygen-suction` −1.13 | `oxygen-suction` |
| Coolant at 6 m/s | `burnout` 8.73 of 6.98 MW/m² | `burnout` |
| An engine with 0.645 of a rated life used | `wear` 0.86 of 0.8 | `wear` |
| Tanks that were filled 6 times, oxygen, and 9 times, alcohol | `oxygen.cycles` 7 and `alcohol.cycles` 10 | none |
| Three new units | `wear` 0.215, `oxygen.cycles` and `alcohol.cycles` 1 | none |
| Two more `vibration` sensors on the engine and a `shell_strain` on the oxygen tank | `instruments` 6.4 kg, `electric-power` 0.510 kW | none |
| 4 kg of nitrogen left in store | `nitrogen` 5.13 of 4 kg | `nitrogen` |
| A stand that holds 90 kN and gives 0.4 kW | `thrust-on-stand` 93.8 of 90 kN, `electric-power` 0.495 of 0.4 kW | both |

## 5.6 Every way to break it, and what is left to read

GDD 3.3 asks that the supplied engine carry enough instruments for the Why trace to reach a physical cause for each way the player can break it on the stand. These are the ways. F numbers are rows of [the failure table](../../simulation/10-failures-and-reliability.md), event numbers are types of [the event table](../../simulation/15-prediction-and-explanation.md#event-types). The last column says in how many of 20 campaigns with different seeds it has to happen.

The loads were chosen to break the strongest unit and not only the average one. A sound metal part holds between 1.0 and 1.2 times its rated strength, so a load of 1.05 times the rating would mostly teach that nothing happens.

**With one or two values of the plan,** from the first minute:

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Throttle 0.70** | `chug` 0.83 against 0.70 | F04. Thrust swings by ±10%, and valves and lines wear ten times as fast. The engine survives | The lowest and highest values of `chamber_pc`, `oxygen_manifold` and `fuel_manifold` stand about 20% apart, `vibration` gains a tone at 215 Hz | command 32, limit crossed 3 (injector pressure drop) | 20 |
| **Run 70 s with the supplied load** | `oxygen.left` −269 kg, `alcohol.left` −206 kg | Both tanks run dry after 59 s, one a little before the other. The flame goes out at the first. The turbine keeps its gas and loses much of its load, so the shaft passes 1.2 times rated speed 0.22 s later if the oxygen ended first, and 0.14 s later if the alcohol did (PRP-M7). F03 | `level` at its lowest, `chamber_pc` and the flow from the dry tank fall, `pump_speed` jumps | planning decision 44 (the duration), runs out 8, limit crossed 3 (speed), part fails 4 | 20 |
| **Load 800 kg of alcohol, run 45 s** | `alcohol.left` −118 kg | The same after 39 s. The alcohol always ends first here, so the shaft needs 0.14 s. The wall doesn't burn through, because the flame goes out with its coolant | The same, for one tank | planning decision 44 (the load), loading 43, runs out 8 with planning decision 44 (the duration) beside it, then the same | 20 |
| **Igniter 0.12 s late** | `chamber-pressure` 39.1 of 19.2 bar | F07. The spike of 2.4 times rated pressure bursts the chamber, rated for 1.8. No warning | `chamber_pc` spikes at the start, `oxygen_valve` and `fuel_valve` show the order of events | command 32, engine starts with a spike 1, part fails 4, explosion 9 | 20 |
| **Oxygen tank at 1.05 bar** | `oxygen-suction` 0.56, and near 0.9 after the runs, because a pump that sinks needs less | The pump draws bubbles from the start and wears ten times as fast. It loses pressure gently, because a slower pump needs less and the smaller flow loses less in the feed line: the average engine starts near 90% of its rated chamber pressure and sinks to 83% by the end. That is right at its chug limit, so about every second engine also begins to shake. The engine survives | `oxygen.gas_pressure` low, `oxygen_inlet` under its limit, `oxygen_pump_outlet`, `chamber_pc` and thrust sag | command 32, limit crossed 3 (inlet pressure) | 19 for event 3 |

**With a switch during the count or the run.** The sheet shows these only if the Procedure throws the switch. By hand, nothing warns.

| Do this | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|
| **Turn off the alcohol tank's gas supply at ignition** | The gas space grows and its pressure falls. After 7.5 s the pump draws bubbles, after 10 s the outside air crushes the tank. F20 | `alcohol.gas_pressure`, and `gas_gauge` even without power | command 32, tank pressure leaves its range 6, buckles 10 | 20 |
| **Shut a feed valve 10 s after ignition** | The line still holds liquid for 1 s. Then the same as a dry tank. F03 | `oxygen_inlet` and `oxygen_flow` fall while `level` stands still | command 32, runs out 8, limit crossed 3 (speed), part fails 4 | 20 |
| **Open the oxygen vent 10 s after ignition** | More gas leaves than the stand can supply (`gas_flow`). The tank falls to the outside pressure, and the pump draws bubbles | `oxygen.gas_pressure`, `vent_position`, `oxygen_inlet` | command 32, tank pressure 6, limit crossed 3 (inlet pressure) | 19 for event 3 |
| **Drain the alcohol tank with its vent shut and its gas off** | The outside air crushes it after about 3 s. F20. The oxygen tank boils and keeps its own pressure | `gas_pressure`, `gas_gauge`, `level` | command 32, tank pressure 6, buckles 10 | 20 |

**With many firings of one engine:**

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Fire the same engine again and again, 30 s each** | `wear` passes 0.8 at the fourth firing | F01, a worn bearing. The line is a warning and not a sentence: 1 or 2 units in 100 are gone by the fourth firing, half by the 13th, five in six by the 20th, nearly all by the 30th | `vibration` rises to five times its usual level over the last tenth of the bearing's life | every cause with a tenth of the share or more, which are firings (engine stops 2), "earlier use", or the build of a weak unit (ground work 43), then limit crossed 3 (life used), part fails 4 | 17 within 30 firings |

**With a new design,** each with the plan of 5.4 but for what the row names:

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause | Of 20 |
|---|---|---|---|---|---|
| **Holes of 2.5 mm** | `tone` 0.63 of 0.40 | F05. The chamber rings at 1,562 Hz, and the wall is gone in half a second. Four in ten of the engines get through 30 s | `vibration` at ten times its usual level | design decision 44, instability 5, part fails 4 | 8 within 30 s |
| **A wall of steel** | `throat-wall` 1,161 of 1,100 K | F06. Burns through some ten seconds after the first sign | `throat_wall_temp` over its limit, then `chamber_pc` falls | design decision 44, limit crossed 3 (wall temperature), part fails 4 | 18 within 30 s |
| **A wall of 1.2 mm** | `wall-strength` 16.9 of 13.6 bar | F06. The coolant pushes the wall in at the start | `fuel_pump_outlet` less `chamber_pc` gives the pressure on the wall, then `coolant_temp` and `chamber_pc` fall | design decision 44, load passes strength 10, part fails 4 | 20 |
| **A bell with area ratio 12** | `separation` 0.89 | F09. The jet leaves the wall, shakes the nozzle and breaks it within half a second | `vibration` doubles, `thrust` | design decision 44, limit crossed 3 (separation), part fails 4 | 20 |
| **An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar** | `alcohol.skin` 8.2 of 4.8 bar | F19. The barrel opens while the pressure comes up, between one second before the start and three seconds after it. The average one holds 5.1 bar, the strongest 5.5 | `gas_pressure`, and `shell_strain` if fitted | design decision 44 (the skin), planning decision 44 (the pressure), tank pressure 6, load passes strength 10, explosion 9 | 20 |

- **A unit can also fail for a flaw of its own** (FLR-M6), such as a blocked passage. Its trace ends at "a flaw in this unit's {part}", when a reading or an opened part shows it.
- **Every chain here works with the 21 sensors and two tanks as supplied.** Take a sensor off, and the chain can stop where that sensor would have spoken. The Why trace then says "unknown beyond this point" and names the reading that would have shown it (GDD 5.10). Not every sensor leaves such a gap: a second reading or the wreck itself often shows the same. 6.1 names the pairs that a test has to try.
- **The wreck is evidence too,** once `inspect` is done (5.7). Before that, the trace shows only what the instruments recorded.
- **None of these is locked, hidden or warned away.** The line is past its limit, the Bench says so, and the player goes ahead with the same two actions as for any other plan ([2.5](02-the-bench.md#25-four-answers)).
- **A tank that runs out before the planned stop** has as causes in the trace what differs from its default (REC 4.8): the duration for the plan of 70 s, load and duration for that of 800 kg.
- **The chain of the thin tank has no command 32.** With a relief valve at 8 bar the control stands at 7.5 bar from the beginning (4.7), and an order that changes nothing isn't sent ([Procedures 2.3](../procedures/02-the-static-fire.md#23-what-it-orders-and-what-that-leaves-on-record)). About 1 barrel in 20 gives way before the gas alone passes the rated pressure, because the alcohol adds 0.1 bar at its foot. That chain has no tank pressure 6 and is whole without it.
- **A rule that waits for the flame to go out is almost always too late.** The turbine valve takes 1.2 s to close, and the shaft needs a fifth of a second to pass its limit (PRP-M7). The rule that saves the engine watches `level` and stops while both tanks still hold enough for the shutdown. The Bench doesn't say so unasked. It is what the first broken pump teaches.
- **A mistake costs a unit and days, never the campaign.** Four engines are on hand at the start, and more can be built.

## 5.7 What a firing costs

Jobs run one after another, in the order of this table, and all belong to the stand's crew. A job takes its hours divided by the crew's hours per day, but not less than its shortest time. Site hours are first figures. Those of the parts come from 3.10 and 4.9.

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

`load` is the crew's work before the filling. The filling itself begins when `count` is done. It is the first part of the run (5.4). At the end of `make_safe` the crew has set every control of tanks, engine and stand back to where it starts, so no test begins with what a hand left behind.

So on a free stand the supplied article is ready to fire 2.6 days after the plan is made, and the stand is free again 2.5 days after the fire. With another engine it is 847 hours and 6.1 days.

One firing in five to six days is a brisk pace for the time. The Army's Redstone team ran [362 static tests in about eight years](https://en.wikipedia.org/wiki/Redstone_Test_Stand) on its first stand, about one every eight days.

**The next count can start while the crew still works on the last firing.** Its jobs queue behind those that are booked. That makes nothing faster or cheaper: the fire comes on the day on which it would have come if the player had waited for the free stand, and every job has the same hours. It only spares them the waiting. The Bench and the bill go by the new firing alone, and the dates count from the end of the queue ([Procedures, 3.2](../procedures/03-commit-gates.md#32-the-starting-commit)).

- **The order** is `make_safe`, `read_data`, `inspect`, then `repair` or `rebuild`, `refit`, `mount`, `check_out`, `load` and `count`. `refit` belongs to the engine that fired and to its bill, also when the next firing takes another one. `fit_sensor` runs beside these. For a unit on the stand it comes after `refit`, and `mount` or `check_out` waits until it is done.
- **The last result has to be kept first,** because the bands narrow and the wear counts from then on. And every unit has to be built. After an explosion the player still waits for new tanks.
- **One count can wait,** not two.
- **Its units stay as they are until the test has ended.** `fit_sensor` is refused for them, because it would change the block, the hours and the prediction. Ordered before the start it is still done, and the start doesn't wait for it: from the order on, the Bench, the prediction and the bill count the unit with its new sensors.
- **What the inspection finds may come after the start.** It stops a clock that runs fast, and stands on the panel of the go until the go is given ([Procedures, 3.4](../procedures/03-commit-gates.md#34-the-panel-of-a-gate)). Whoever then wants another plan stops the test. That costs nothing as long as none of its jobs has begun.
- **If it finds a unit of the waiting count lost,** though no sensor had shown it, the count ends by itself, also at no cost ([Procedures, 4.4](../procedures/04-running-a-test.md#44-stopping-the-test)). If it finds another unit lost, `repair` goes in before the count, and if it was the engine, `refit` falls away. The dates move by that, up to two days. They would have moved by the same if the player had waited.

**In the assembly building** two jobs run beside these (5.3). `build` takes the hours of a unit (1.9). `fit_sensor` takes 8 hours for each sensor fitted to a finished unit or taken off it, and at least half a day. If that unit is on the stand, the stand waits for it. What comes back from a flight adds four more, by the same fitters: `inspect`, `teardown`, `overhaul` and `refit` (SIT 3.5).

**If it breaks,** the Site adds one job after `inspect`. It is booked when the test has ended, so that every date shown from then on contains it, and only a loss that nobody had seen adds it when the inspection finds it. The worst thing on the record decides which:

| What happened | Failures of 5.6 | Lost | Job | Days |
|---|---|---|---|---|
| It stayed inside the engine | F01, F03, F05, F06, F09 | The engine | `repair`, 320 h, at least 2 days | 2.0 |
| A tank was crushed | F20 | That tank, and the engine too if its pump raced | `repair`, the same | 2.0 |
| Something exploded, or a tank burst | F07, F19, and any other that ends in an explosion (event 9) | All three units | `rebuild`, 3,000 h, at least 14 days | 18.8 |

- `make_safe`, `read_data` and `inspect` run as planned, because the wreck is where the answers are. `refit` falls away when the engine is lost.
- Replacements are built in the assembly building while the stand is repaired. A pair of tanks takes 1,909 hours, 6 days.
- [One stand of the 1950s was firing again 21 days after an explosion](https://enginehistory.org/Rockets/hjohnstone.shtml).

**Everything planned is known before the Commit** and is charged exactly as shown, less `refit` when the engine is lost. The repair isn't in the bill, because nobody plans one. One line under the bill names it: "If it breaks: 2 days of repair, 19 after an explosion." A test can't be made cheaper by leaving out a job. It is cheaper with fewer sensors, smaller loads and smaller parts, and each of these has its price.

## 5.8 One change worked through

The player types 20 bar in place of 16 and sets the wall to `auto`. The left column is the next unit of block 1, the right one the first unit of the new block.

| | Before | After |
|---|---|---|
| Thrust at sea level | 93.8 kN, ±2.0% | 122.1 kN, ±3.1% |
| Specific impulse at sea level | 209.6 s, ±1.6% | 217.9 s, ±2.0% |
| Dry mass | 234 kg | 259 kg |
| Wall | 2.5 mm, 836 K | 3.1 mm, 975 K |
| `throat-wall` used | 67% | 85% |
| `burnout` used | 79% | 86% |
| `tone` used | 78% | 87%, may pass its limit |
| `chug` | 0.83 | 0.78 |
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
- **The campaign opens** on 1 January 1951 at 00:22 UTC, which is 19:00 on the evening of 31 December by the Sun at the Site (SIT 5.7), with `mount`, `check_out`, `load` and `count` done. The run begins at that moment, so the first firing comes at minute 4 (5.4, CAM 2.5). Nothing before the fire is charged for it. What follows is: `make_safe`, `read_data`, `inspect` and `refit`, 344 h and 2.5 days.
- **The first firing** brings number 7 to ±0.72% and ±0.99%. The next unit is still at ±2.02% and ±1.61%, because units differ.

So the first firing visibly narrows the band of this engine. Firing it a second time teaches little: ±0.72% becomes ±0.68%. From the fifth firing on it teaches nothing new. The Bench says all of this before the player spends five days ([2.6](02-the-bench.md#26-what-a-test-would-teach)).

## 5.10 The first quarter of an hour

The campaign document owns the first session. This document has to make these moments possible:

| Moment | What the Bench or the stand needs |
|---|---|
| Minute 4, the first firing | The defaults of 5.4 fire without a field to fill in, and nothing is past a limit |
| Straight after, the Bench opens | It shows the article that just fired and the closest limit. Once the result is kept, the bands that narrowed are marked (2.1) |
| The second firing, "find where it breaks": the first explained failure | One value of the plan is freed, and the player makes the Call on when the engine will fail (CAM 2.5). The surest is `duration`. At 70 s the sheet says that both tanks run dry, the Lines show when, and 20 of 20 engines break about 59 s after ignition. The Why trace runs from the planned duration to the broken pump, complete with the supplied sensors. The late igniter does the same in a second, with a bang |
| Or a gentler one | The head of the sheet names chugging. The throttle at 0.70 takes it past its limit. The engine shakes and lives, and the trace names the cause |
| The first change to a design | One dragged dimension changes the thrust, the sheet and the days at once |

The days between these firings pass at warp, so both fit into the quarter of an hour (GDD 8.4). Every row of the first table in 5.6 is one or two values away. The dry tanks cost an engine and 2 days of repair, and the bang costs all three units and 19 days.
