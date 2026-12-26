# 05 An engine and two tanks on the first stand

What the player plans, what the Margin Sheet says about it, how it can break, what the traces show afterward, and what it costs. The physics of a good firing is on the simulation team's page about [the first static firing](../../simulation/missions/first-static-firing.md).

## 5.1 The article on the stand

An engine doesn't fire alone. The article on the stand is an assembly (GDD 2.3) of three parts with fixed names:

| Part | Family | Supplied |
|---|---|---|
| `engine` | `base.liquid-engine` | block 1 |
| `oxygen` | `base.tank` with `lox` | block 1 |
| `alcohol` | `base.tank` with `ethanol75` | block 2 |

It is one Article, with one Margin Sheet, one Console and a block of its own. Changing any part starts a new block of the assembly ([technical design 06, section 7](../../tech/06-content-and-assets.md#7-content-as-text)). Its file is `packs/base/sites/stand/stand-article.vehicle.toml`. The two lines join each tank's outlet to the pump inlet of the same propellant.

Two reasons keep an assembly from closing, besides those of its parts:

| Reason | When | What the Bench says |
|---|---|---|
| `wrong-propellant` | A tank holds something its engine doesn't burn, or two tanks hold the same | This engine burns liquid oxygen and alcohol, and neither tank holds {propellant}. |
| `does-not-fit` | A part is larger than the stand takes (5.3) | The {part} is {length} m {long / across}, and this stand takes {limit} m. |

## 5.2 Results that join engine and tank

The player can type how long a tank should last. These pairs stand in the `[solve]` table of the assembly's draft, because each needs two parts.

| Type this | Solves | Written as |
|---|---|---|
| Oxygen lasts | `oxygen.barrel_length` | `oxygen.barrel_length = "oxygen.burn_time = 90 s"` gives 1.70 m |
| Alcohol lasts | `alcohol.barrel_length` | `alcohol.barrel_length = "alcohol.burn_time = 90 s"` gives 1.76 m |

`burn_time` counts a full tank, less what stays behind when the pump starts to draw gas, at the engine's full thrust and design mixture. What stays behind is the liquid in the line and a layer over the outlet, 0.69 times the outlet's own depth scale (PRP-M8, PRP-M17): 50 kg of oxygen and 38 kg of alcohol for the supplied tanks.

## 5.3 What the first stand offers

A stand is part of a Site. It has no Margin Sheet and no Heritage of its own. Its values are in `packs/base/sites/stand/`. The later document on Sites owns them, and until then these are the first figures.

| Value | First figure | Used for |
|---|---|---|
| Thrust rating | 250 kN | Line `thrust-on-stand` |
| Largest engine | 2.0 m long, 1.2 m across at the exit | `does-not-fit` |
| Largest tank | 6.0 m long, 2.5 m across | `does-not-fit` |
| Electric power | 5 kW | Line `electric-power` |
| Nitrogen | 300 kg in bottles at 200 bar, refilled overnight | Line `nitrogen` |
| Propellant | Whatever the plan needs, delivered each day | |
| Water for the deflector | 180 kg/s for as long as the engine runs | The picture and the sound |
| Stand crew | 20 people, 160 hours of labor a day | Days of a firing |
| Assembly building | 40 people, 320 hours of labor a day | Days of a build |
| Places for an article | 1 | One firing at a time |

The stand has its own channels: `thrust` (`measure.force`, two load cells), `outside_pressure`, `outside_temp`, `nitrogen_pressure` with a gauge that needs no power, `deluge` (`command.switch`) with its flow, `oxygen_fill`, `alcohol_fill` and `drain`. They cost nothing on the Margin Sheet, because they stay when the article leaves.

## 5.4 The plan

A firing is a Procedure, and the plan is the set of values it is given. The Bench always has one, and the supplied article starts with the defaults below. All of them can be accepted by going ahead (GDD 5.3).

| Value | Shown as | Default | Range |
|---|---|---|---|
| `duration` | Run for | 30 s | 1 to 600 s |
| `engine.throttle` | Thrust | 1.00 | as the control |
| `engine.mixture_trim` | Mixture | 0 | as the control |
| `engine.igniter_delay` | Igniter | −0.20 s | as the control |
| `engine.main_valve_delay` | Main valves | 1.0 s | as the control |
| `oxygen.loaded_mass` | Oxygen loaded | 1,560 kg | 0 to `capacity` |
| `alcohol.loaded_mass` | Alcohol loaded | 1,200 kg | 0 to `capacity` |
| `oxygen.gas_setting` | Oxygen tank pressure | 2.4 bar | as the control |
| `alcohol.gas_setting` | Alcohol tank pressure | 2.2 bar | as the control |

- **A changed design keeps the plan** of the assembly it came from. A load over the new `capacity` drops to it. An assembly that comes from no other starts with full tanks and the defaults.
- **The load counts at ignition.** The stand tops up the oxygen until the Commit Gate, so boil-off costs nothing before it.
- **A step may change throttle and mixture during the run.** The sheet then uses the worst moment of the plan for each line.

## 5.5 Every line of the Margin Sheet

A line has an id that never changes, a value with its band, a limit where there is one, and a bar that shows how much of the limit is used. How lines behave is in [BEN 1.6](01-articles.md#16-the-margin-sheet). "Limit" says where the player gets into trouble, and the last column where that number comes from.

The ids below belong to the schemas. In an assembly they carry the name of the part: `engine.throat-wall`, `oxygen.relief`. Lines of the assembly itself have no part.

**Mass**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `dry-mass` | engine, tank | Dry mass | none on a stand | 215, 67 and 68 kg | | |
| `instruments` | assembly | Instruments | none on a stand | 5.8 kg | | 0.2 kg for each sensor, first figure |

**Propellant**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `oxygen-left` | assembly | Oxygen left at the end | at least 0 | 747 kg | 50% | Load, less what stays behind |
| `alcohol-left` | assembly | Alcohol left at the end | at least 0 | 576 kg | 50% | The same |

**Power**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `pump-power` | engine | Power of the pumps | none: the turbine is sized for it | 133 kW | | |
| `electric-power` | assembly | Electric power | what the Site gives | 0.50 of 5 kW | 10% | 5 W for each sensor, 150 W for the controller, 200 W for valves. First figures |

**Heat**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `throat-wall` | engine | Throat wall | 1,100 K for nickel and steel, 800 K for copper | 835 K | 67% | PRP-M6. Counted from 293 K |
| `burnout` | engine | Heat into the throat | 0.85 of the burnout flux | 8.7 of 11.0 MW/m² | 78% | PRP-M6 |
| `coolant-outlet` | engine | Alcohol leaving the wall | its boiling point | 350 of 469 K | 32% | PRP-M17. Counted from 293 K |

**Consumables**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `turbine-gas` | engine | Peroxide for the turbine | what is aboard | 20 of 49 kg | 40% | `peroxide_mass` |
| `nitrogen` | assembly | Nitrogen | what the Site has | 5 of 300 kg | 2% | 1.1 times the gas that fills both tanks at the end (PRP-M17), at 290 K |
| `boil-off` | tank | Boil-off | none: the stand tops up | 4.2 kg/min of oxygen | | |

**Dose**

No lines. The sheet says "none on this stand".

**Loads and wear**

| Line | Part | Shown as | Limit | Supplied, 30 s | Used | Limit from |
|---|---|---|---|---|---|---|
| `chamber-pressure` | engine | Highest chamber pressure | 1.2 times rated | 17.4 of 19.2 bar | 91% | Document 02, section 7. The start overshoots by up to 9%, or by the spike of a late igniter (3.8) |
| `pump-speed` | engine | Pump speed | 1.20, 1.15 or 1.10 times rated, by build | 9,944 of 11,933 rpm | 83% | 3.2 |
| `oxygen-suction` | assembly | Suction margin, oxygen | at least 1 | 3.7 | 27% | PRP-M8: pressure above vapor pressure at the inlet, over what the pump needs |
| `alcohol-suction` | assembly | Suction margin, alcohol | at least 1 | 2.0 | 50% | The same |
| `chug` | engine | Lowest thrust before it chugs | the lowest throttle of the plan | 0.82 of 1.00 | 82% | PRP-M9 |
| `tone` | engine | Tone index | 0.40 | 0.32 | 79% | PRP-M10. At 0.40, 5% of engines go unstable in 150 s |
| `separation` | engine | Hold on the nozzle wall | at least 1 | 3.2 | 31% | PRP-M3, at the lowest throttle |
| `wall-strength` | engine | Wall at the throat | the wall it has | 2.35 of 2.5 mm | 94% | `wall_needed`, which includes a factor of 1.4 |
| `wear` | engine | Life used after this firing | 0.8 | 0.22 | 27% | PRP-M11: 0.2 for each start, 1/2,000 for each second at full thrust, plus what the unit has used |
| `relief` | tank | Tank pressure | the relief pressure | 2.4 of 2.9, 2.2 of 2.7 bar | 83%, 81% | `relief_pressure` |
| `skin` | tank | Barrel skin | the skin it has | 0.55 of 1.6, 0.51 of 1.6 mm | 35%, 32% | `skin_needed`, which includes a factor of 1.4 |
| `outside-pressure` | tank | Lowest pressure against outside | `crush_pressure` below outside | above outside | 0% | STR-M2 |
| `cycles` | tank | Fillings used after this one | `rated_cycles` | 1 of 6,600,000 | 0% | STR-M13 |
| `thrust-on-stand` | assembly | Thrust on the stand | what the Site takes | 94 of 250 kN | 38% | 5.3 |

- **Where the values come from.** Right after an edit, from `design`. When the new runs of the plan are done, from their center run, so the sheet and the Line never disagree. For this plan the two differ by less than 1%.
- **Used** is value over limit for a limit from above, limit over value for a limit from below, and for `oxygen-left` and `alcohol-left` the share of the usable load that the run burns. For temperatures both are counted from 293 K.
- **The closest limit** is the line with the largest "used" among `throat-wall`, `burnout`, `coolant-outlet`, `oxygen-suction`, `alcohol-suction`, `chug`, `tone`, `separation`, `wear`, `turbine-gas`, `oxygen-left` and `alcohol-left`. The others are left out because every sound design sits near them: a wall is as thin as it may be, and every start overshoots. A line that is past its limit always comes first, whichever it is.

For the supplied plan the closest limit is `chug`: "The closest limit is chugging. Below 82% of full thrust this engine runs rough." That is also the best first experiment, because chugging shakes the engine and doesn't destroy it.

## 5.6 Every way to break it, and what is left to read

GDD 3.3 asks that the supplied engine carry enough instruments for the Why trace to reach a physical cause for each way the player can break it on the stand. These are the ways. F numbers are rows of [the failure table](../../simulation/10-failures-and-reliability.md), event numbers are types of [the event table](../../simulation/15-prediction-and-explanation.md#event-types).

**With the plan alone,** which the player can change from the first minute:

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause |
|---|---|---|---|---|
| **Throttle to 0.75** | `chug` 0.82 against 0.75 | F04. Thrust swings by 10%, and valves and lines wear ten times as fast. The engine survives | `chamber_pc`, `oxygen_manifold` and `fuel_manifold` swing at about 230 Hz, `vibration` rises | command 32, limit crossed 3 (injector pressure drop), reading leaves its band 42 |
| **Oxygen tank at 1.2 bar** | `oxygen-suction` 0.90 | The pump loses pressure from second 13 on, and wears. Under 0.4 it races (F03) | `oxygen.gas_pressure` low, `oxygen_inlet` under its limit, `oxygen_pump_outlet` and thrust sag, `pump_speed` jumps | command 32, limit crossed 3 (inlet pressure), then 4 (F03) if it races |
| **Load 800 kg of alcohol and run 45 s** | `alcohol-left` −118 kg | Alcohol is out at 39 s. The wall loses its coolant and heats by 750 K each second, and the pump draws gas and races. F06 or F03, whichever comes first | `alcohol.level` at its lowest, `fuel_flow` falls, `throat_wall_temp` climbs, `pump_speed` jumps | loading 43, runs out 8, limit crossed 3 (wall or speed), part fails 4 |
| **Igniter 0.08 s late** | `chamber-pressure` 29.6 of 19.2 bar | F07. The chamber breaks at 1.8 times rated pressure, times the strength of this unit. No warning | `chamber_pc` spikes at the start, `oxygen_valve` and `fuel_valve` show the order of events | command 32, engine starts with a spike 1, part fails 4, explosion 9 |
| **Main valves before the igniter** | `chamber-pressure`, far past | The same, always fatal | The same | The same |
| **Close the gas supply of the alcohol tank** | `alcohol-suction` under 1, `alcohol.outside-pressure` | The gas space grows and its pressure falls. After about 10 s the pump starves, and then the outside air crushes the tank (F20) | `alcohol.gas_pressure`, and `gas_gauge` even without power | command 32, tank pressure leaves its range 6, buckles 10 |
| **Fire the same engine again and again,** or for minutes at 1.07 | `wear` over 0.8 at the fourth firing | F01. A worn bearing: less thrust, then a stop or a burst | `vibration` rises to five times its usual level over the last tenth of the bearing's life, `turbine_temp` rises | limit crossed 3 (life used), part fails 4 |

**With a new design:**

| Do this | Line that says so | What happens | What the instruments show | Chain, from the cause |
|---|---|---|---|---|
| **Holes of 2.5 mm** | `tone` 0.63 of 0.40 | F05. The chamber rings at 1,545 Hz, and the wall is gone in half a second | `vibration` to ten times its usual level | design decision 44, instability 5, part fails 4 |
| **A wall of steel** | `throat-wall` 1,189 of 1,100 K | F06. Burns through some ten seconds after the first sign | `throat_wall_temp` over its limit, then `chamber_pc` falls | design decision 44, limit crossed 3 (wall temperature), part fails 4 |
| **A wall of 1.5 mm** | `wall-strength` 2.15 of 1.5 mm | F06. The coolant pushes the wall in | `fuel_pump_outlet` less `chamber_pc` gives the pressure on the wall, then `coolant_temp` and `chamber_pc` fall | design decision 44, load passes strength 10, part fails 4 |
| **A bell with area ratio 12** | `separation` 0.89 | F09. The jet leaves the wall, shakes the nozzle and breaks it | `vibration`, `thrust` | design decision 44, limit crossed 3 (separation), part fails 4 |
| **A tank relief at 15 bar with a skin of 1.6 mm, filled to 14.5** | `oxygen.skin` past, `oxygen.relief` near | F19. The barrel opens at about 13.6 bar | `gas_pressure`, and `shell_strain` if fitted | design decision 44, command 32, tank pressure 6, load passes strength 10, explosion 9 |

- **A unit can also fail for a flaw of its own** (FLR-M6), such as a blocked passage. Its trace ends at "a flaw in this unit's {part}", when a reading or an opened part shows it.
- **Every chain here works with the 21 sensors and two tanks as supplied.** Take a sensor off, and the chain stops where that sensor would have spoken. The Why trace then says "unknown beyond this point" and names the reading that would have shown it (GDD 5.10).
- **None of these is locked, hidden or warned away.** The line is past its limit, the Bench says so, and the player goes ahead with one more action (BEN 2.5).
- **A mistake costs a unit and days, never the campaign.** Four engines are on hand at the start, and more can be built.

## 5.7 What a firing costs

Jobs run one after another. A job takes its hours divided by the crew's hours per day, but not less than its shortest time. Site hours are first figures. Those of the parts come from 3.10 and 4.9.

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

**If it breaks.** The Site adds a job `repair`: 320 h and at least 2 days if the failure stayed inside the engine, 3,000 h and at least 14 days after an explosion or a tank rupture. The parts that broke are lost. [One stand of the 1950s was firing again 21 days after an explosion](https://enginehistory.org/Rockets/hjohnstone.shtml).

**Everything here is known before the Commit** and is charged exactly as shown. A test can't be made cheaper by leaving out a job. It is cheaper with fewer sensors, smaller loads and smaller parts, and each of these has its price.

## 5.8 One change worked through

The player types 20 bar in place of 16 and sets the wall to `auto`.

| | Before | After |
|---|---|---|
| Thrust at sea level | 93.8 kN, ±2.0% | 122.1 kN, ±3.1% |
| Specific impulse at sea level | 209.6 s | 217.9 s |
| Dry mass | 215 kg | 254 kg |
| Wall | 2.5 mm, 835 K | 3.1 mm, 983 K |
| `throat-wall` used | 67% | 86% |
| `burnout` used | 78% | 88% |
| `tone` used | 79% | 88% |
| `chug` | 82% of thrust | 78% of thrust |
| Oxygen left after 30 s | 747 kg | 554 kg |
| Tanks last | 59 s | 47 s |
| Closest limit | `chug` | `tone` |
| Touched | | all five subsystems, because chamber pressure touches all |
| Work to build one | 4,893 h, 15 days | 5,220 h and 3,722 h for drawings and tools, 28 days |
| Then to the first firing | 2.6 days | 3.6 days, with the change of engine |
| Band of thrust after one firing | ±0.7% | ±0.7% |

What the player can read from it: four more bars give 30% more thrust and cost the wall most of its margin. The design is untested and its band wider, but by one firing it is as well known as the old one. That firing is a month away.

The bands are 2.58 standard deviations to either side, which holds one number in 99% of cases. The bands of traces are wider (PRE-M6).

## 5.9 What the agency knows on the first day

The Bench needs this to draw its first bands, and the numbers come from PRE-M1 to M3.

- **Heritage of engine block 1:** six earlier units, each fired once for 30 s at full thrust on this stand. That puts one standard deviation at 0.79% in thrust and 0.63% in specific impulse for a unit that has never been fired.
- **On hand:** four units of engine block 1, serial numbers 7 to 10, never fired. Number 7 is on the stand, the others are in the assembly building. One oxygen and one alcohol tank are on the stand.
- **The first firing** brings number 7 to 0.28% and 0.38%. The next unit starts at 0.79% again, because units differ.

So the first firing visibly narrows the band, and firing the same unit a second time teaches nothing new: 0.28% becomes 0.26%, two hundredths of a percent. The Bench can say both before the player spends five days (BEN 2.6).

## 5.10 The first quarter of an hour

The campaign document owns the first session. This document has to make these moments possible:

| Moment | What the Bench or the stand needs |
|---|---|
| Minute 4, the first firing | The defaults of 5.4 fire without a field to fill in, and nothing is past a limit |
| Straight after, the Bench opens | It shows the article that just fired, with the band that just narrowed marked, and the closest limit named |
| Until minute 15, "find where it breaks" | Each row of the first table in 5.6 takes one or two values of the plan. Throttle comes first, because it is the closest limit |
| The first explained failure | The chain of its row, complete with the supplied sensors |
| The first change to a design | One dragged dimension changes the thrust, the sheet and the days at once |
