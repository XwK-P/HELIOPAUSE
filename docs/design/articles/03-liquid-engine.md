# 03 The liquid engine

Family `base.liquid-engine`, schema `family.engine/1`, file `packs/base/families/engine/liquid-engine.family.toml`. The agency owns this family from the first minute, and Heritage on one small engine with it (GDD 3.3).

The physics is in [simulation document 02](../../simulation/02-propulsion.md). It uses `PRP-M` numbers, which appear below. All results come from [check_engine_and_tank.py](checks/check_engine_and_tank.py).

## 3.1 Five subsystems

| Id | Shown as | What is in it |
|---|---|---|
| `chamber` | Chamber | Injector, igniter, combustion chamber |
| `nozzle` | Nozzle | The bell below the throat |
| `cooling` | Cooling | The coolant passage and the hot wall, from the injector to the nozzle exit |
| `pumps` | Pumps | Both pumps, the turbine, and its peroxide with tank and catalyst |
| `valves` | Valves | Main valves, lines, mixture valve and controller |

## 3.2 Choices

A choice with one name is a fixed line on the Bench, not a menu. The file names only what works today ([technical design 06, 7.1](../../tech/06-content-and-assets.md#71-family-files)).

| Id | Shown as | Names at the Stand (default first) | Touches | What it trades |
|---|---|---|---|---|
| `propellants` | Propellants | `lox-ethanol75` | all | One name for now |
| `cycle` | Drive | `peroxide-turbine` | all | One name for now |
| `cooling` | Cooling | `regenerative` | all | One name for now. The alcohol flows once along the wall before it burns |
| `injector` | Injector | `like-on-like` | chamber | One name for now |
| `wall_material` | Wall metal | `nickel`, `copper-chromium`, `steel-304l` | cooling | Copper runs 290 K cooler, but reaches burnout sooner and takes 1.4 times the work. Steel takes 0.7 times the work and runs 350 K hotter, so it suits pressures below about 12 bar |
| `damping` | Damping | `none`, `baffles`, `cavities`, `baffles-and-cavities` | chamber | They divide the tone index by 2, 1.5 and 3 and cost specific impulse, mass and work |
| `inducers` | Inducers | `none`, `fitted` | pumps | Pumps that turn a quarter faster and weigh less, or a much lower inlet pressure, for 160 hours of work |
| `build` | Build | `sturdy`, `conventional`, `light` | all | Mass against strength and work: see below |

| `build` | Mass factor | Bursts at, times rated pressure | Pump speed limit, times rated | Work factor | Dry mass of the supplied design |
|---|---|---|---|---|---|
| `sturdy` | 1.6 | 1.8 | 1.20 | 0.8 | 215 kg |
| `conventional` | 1.0 | 1.5 | 1.15 | 1.0 | 134 kg |
| `light` | 0.53 | 1.35 | 1.10 | 1.4 | 71 kg |

A stand doesn't care what an engine weighs. A rocket does. So `light` looks like a bad bargain until the engine has to fly, and the Bench says so on the line for dry mass: "no limit on a stand".

## 3.3 Numbers

Every value is a whole number of steps, counted from zero. The defaults are the supplied engine. The ends of a range are where the simulation's tables or formulas end, not what is sensible.

| Id | Shown as | Range | Step | Default | Touches |
|---|---|---|---|---|---|
| `chamber_pressure` | Chamber pressure | 3 to 400 bar | 0.1 bar | 16 bar | all |
| `throat_diameter` | Throat diameter | 5 to 1500 mm | 0.1 mm | 240 mm | all |
| `area_ratio` | Area ratio | 1.5 to 400 | 0.01 | 4 | nozzle, cooling |
| `mixture_ratio` | Mixture ratio, oxygen to fuel | 0.70 to 2.00 | 0.01 | 1.30 | chamber, cooling, pumps |
| `contraction_ratio` | Contraction ratio | 1.30 to 5.00 | 0.01 | 3.00 | chamber, cooling, pumps |
| `characteristic_length` | Characteristic length | 0.50 to 2.00 m | 0.01 m | 1.00 m | chamber, cooling |
| `bell_length` | Bell length, share of a 15° cone | 0.60 to 1.00 | 0.01 | 0.80 | nozzle, cooling |
| `film_cooling` | Film cooling, share of the fuel | 0 to 0.18 | 0.01 | 0.10 | chamber, cooling |
| `wall_thickness` | Wall at the throat | 1.0 to 10.0 mm | 0.1 mm | 2.5 mm | cooling |
| `coolant_speed` | Coolant speed at the throat | 3 to 60 m/s | 0.5 m/s | 15 m/s | cooling, pumps |
| `orifice_diameter` | Injector holes | 1.0 to 12.0 mm | 0.1 mm | 5.0 mm | chamber |
| `injector_drop` | Injector pressure drop, share of chamber pressure | 0.05 to 0.50 | 0.01 | 0.25 | chamber, pumps |
| `pump_inlet_pressure` | Lowest pump inlet pressure | 1.20 to 6.00 bar | 0.01 bar | 1.57 bar | pumps |
| `peroxide_time` | Peroxide aboard, seconds at full thrust | 5 to 600 s | 1 s | 75 s | pumps |

`wall_thickness` can be `auto`: the thinnest wall that holds the coolant's pressure with a factor of 1.4 (PRP-M6). Its default is the number 2.5 mm, because the supplied engine is a design that exists. When the player changes anything else, the Bench offers `auto` beside the wall and doesn't switch to it by itself.

**What each number is in the metal, and its price both ways.** A number whose price one way is only felt in flight says so on the Bench.

| Number | Turn it up | Turn it down |
|---|---|---|
| Chamber pressure | More thrust, better specific impulse at sea level. A hotter wall, more peroxide, more mass, closer to a tone | Cooler and lighter. Less thrust, poor specific impulse at sea level, chugs at a higher throttle |
| Throat | Thrust grows with its area. So do mass, work and the tone index | Small, cheap and quiet. The passage gets too narrow and the coolant hotter |
| Area ratio | Better in vacuum. Worse at sea level, heavier, and above 10 the jet leaves the wall at 16 bar | Lighter. Worse in vacuum, which a stand at sea level doesn't show |
| Mixture ratio | More oxygen for each kilogram of alcohol. Best near 1.3, so both ways cost specific impulse | The same. It also decides which tank runs dry first |
| Contraction ratio | A short, wide chamber. A higher tone index | A long, slim chamber with more wall to cool, and slightly harder work for the pumps |
| Characteristic length | Burns more completely and throttles deeper. Longer, heavier, warmer coolant | Shorter and lighter. Burns less completely, and chugs sooner |
| Bell length | More thrust from the same flow. Longer and heavier, more work | The reverse |
| Film cooling | A cooler wall. Each hundredth costs 0.47 s of specific impulse | A hotter wall, a better engine |
| Wall | Holds more pressure, but **runs hotter**, about 110 K for each millimeter of nickel | Cooler, until the coolant's pressure pushes it in |
| Coolant speed | Farther from burnout. A higher jacket pressure, so a thicker wall and more peroxide | Less load on pumps and wall, closer to burnout |
| Injector holes | Coarse spray: steadier, fewer holes to drill, burns less well | Fine spray: burns better, sings, hundreds of holes |
| Injector drop | Throttles deeper without chugging. The pumps work harder, and the tone index rises | Easier on the pumps, and chugs even at full thrust below 0.20 |
| Lowest inlet pressure | Faster, lighter pumps. The tanks have to supply that pressure | Slow, heavy pumps that drink from a nearly empty tank |
| Peroxide aboard | Longer runs. Mass that a rocket has to lift | The engine stops when it is gone |

The Bench shows a figure's reason when asked. For the wall that is: "The hot side is hotter because the heat has farther to go". Players expect the opposite, and it is the first thing about cooling that this engine teaches.

## 3.4 What single changes do

The supplied engine with one value changed and nothing else, the wall still 2.5 mm. "Flux over burnout" may reach 0.85. "Wall needed" may reach the wall it has. "Chugs below" is a share of full thrust.

| Change | Thrust, kN | Specific impulse, sea and vacuum, s | Dry mass, kg | Peroxide, kg/s | Throat wall, K | Wall needed, mm | Flux over burnout | Chugs below | Tone index | Pump speed, rpm | Work, h |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Supplied** | 93.8 | 209.6, 250.6 | 215 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 9,944 | 4,893 |
| Chamber pressure 13 bar | 72.6 | 199.9, 250.3 | 188 | 0.44 | 779 | 2.03 | 0.57 | 0.87 | 0.29 | 11,023 | 4,647 |
| Chamber pressure 20 bar | 122.1 | 217.9, 250.7 | 249 | 1.01 | 903 | 2.86 | 0.78 | 0.78 | 0.35 | 8,902 | 5,220 |
| Chamber pressure 25 bar | 157.6 | 224.5, 250.6 | 289 | 1.57 | 974 | 3.56 | 0.91 | 0.73 | 0.39 | 7,969 | 5,626 |
| Chamber pressure 30 bar | 193.2 | 228.7, 250.4 | 326 | 2.26 | 1,038 | 4.36 | 1.03 | 0.70 | 0.43 | 7,280 | 6,029 |
| Throat 120 mm | 23.4 | 209.1, 250.0 | 54 | 0.17 | 882 | 1.31 | 0.75 | 0.82 | 0.16 | 19,888 | 3,249 |
| Throat 200 mm | 65.1 | 209.5, 250.5 | 150 | 0.46 | 847 | 2.01 | 0.69 | 0.82 | 0.26 | 11,933 | 4,298 |
| Throat 300 mm | 146.6 | 209.7, 250.7 | 335 | 1.02 | 821 | 2.87 | 0.64 | 0.82 | 0.40 | 7,955 | 5,872 |
| Area ratio 3 | 93.8 | 209.8, 240.5 | 189 | 0.65 | 835 | 2.33 | 0.67 | 0.82 | 0.32 | 9,944 | 4,689 |
| Area ratio 6 | 90.1 | 201.3, 262.8 | 255 | 0.66 | 835 | 2.38 | 0.67 | 0.82 | 0.32 | 9,944 | 5,312 |
| Area ratio 10 | 77.4 | 173.1, 275.5 | 312 | 0.66 | 836 | 2.40 | 0.67 | 0.82 | 0.32 | 9,944 | 6,178 |
| Mixture ratio 1.1 | 93.0 | 206.4, 247.1 | 213 | 0.67 | 830 | 2.31 | 0.66 | 0.83 | 0.31 | 9,646 | 4,910 |
| Mixture ratio 1.5 | 93.8 | 208.3, 249.0 | 217 | 0.65 | 828 | 2.37 | 0.65 | 0.81 | 0.32 | 9,618 | 4,889 |
| Contraction ratio 2 | 93.8 | 209.5, 250.5 | 218 | 0.68 | 837 | 2.52 | 0.67 | 0.82 | 0.26 | 9,944 | 5,016 |
| Contraction ratio 4 | 93.8 | 209.6, 250.6 | 214 | 0.65 | 835 | 2.30 | 0.67 | 0.82 | 0.37 | 9,944 | 4,849 |
| Characteristic length 0.8 m | 93.8 | 207.8, 248.5 | 212 | 0.66 | 837 | 2.33 | 0.67 | 0.92 | 0.32 | 9,902 | 4,765 |
| Characteristic length 1.4 m | 93.8 | 211.1, 252.3 | 221 | 0.66 | 834 | 2.39 | 0.66 | 0.68 | 0.32 | 9,980 | 5,156 |
| Bell length 0.6 | 89.9 | 201.0, 242.0 | 204 | 0.65 | 835 | 2.33 | 0.67 | 0.82 | 0.32 | 9,944 | 4,744 |
| Bell length 1.0 | 95.4 | 213.1, 254.1 | 221 | 0.66 | 836 | 2.39 | 0.67 | 0.82 | 0.32 | 9,944 | 5,023 |
| Film cooling 0 | 93.6 | 214.6, 256.6 | 215 | 0.64 | 861 | 2.41 | 0.71 | 0.82 | 0.31 | 10,069 | 4,873 |
| Film cooling 0.18 | 93.6 | 206.1, 246.5 | 215 | 0.67 | 808 | 2.30 | 0.62 | 0.82 | 0.32 | 9,872 | 4,905 |
| Wall 1.5 mm | 93.8 | 209.6, 250.6 | 207 | 0.66 | 705 | 2.15 | 0.71 | 0.82 | 0.32 | 9,944 | 4,893 |
| Wall 4 mm | 93.8 | 209.6, 250.6 | 227 | 0.66 | 1,004 | 2.73 | 0.61 | 0.82 | 0.32 | 9,944 | 4,893 |
| Coolant speed 8 m/s | 93.7 | 209.7, 250.8 | 210 | 0.59 | 828 | 1.78 | 0.92 | 0.82 | 0.32 | 9,944 | 4,834 |
| Coolant speed 20 m/s | 93.8 | 209.4, 250.3 | 221 | 0.74 | 841 | 3.13 | 0.58 | 0.82 | 0.32 | 9,944 | 4,967 |
| Holes 2.5 mm | 93.8 | 211.7, 253.1 | 215 | 0.65 | 833 | 2.35 | 0.66 | 0.82 | 0.63 | 9,995 | 5,365 |
| Holes 8 mm | 93.8 | 208.1, 248.8 | 215 | 0.66 | 837 | 2.35 | 0.67 | 0.83 | 0.20 | 9,910 | 4,799 |
| Injector drop 0.18 | 93.7 | 209.7, 250.7 | 213 | 0.62 | 833 | 2.19 | 0.67 | 1.05 | 0.27 | 9,944 | 4,890 |
| Injector drop 0.35 | 93.8 | 209.5, 250.4 | 218 | 0.71 | 838 | 2.59 | 0.67 | 0.64 | 0.37 | 9,944 | 4,912 |
| Lowest inlet 1.3 bar | 93.8 | 209.6, 250.5 | 233 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 6,048 | 4,900 |
| Lowest inlet 2.4 bar | 93.7 | 209.7, 250.7 | 204 | 0.63 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 14,062 | 4,869 |
| Peroxide 30 s | 93.8 | 209.6, 250.6 | 214 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 9,944 | 4,893 |
| Peroxide 150 s | 93.8 | 209.6, 250.6 | 216 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 9,944 | 4,893 |
| Wall metal `copper-chromium` | 93.8 | 209.6, 250.6 | 215 | 0.66 | 549 | 1.44 | 0.76 | 0.82 | 0.32 | 9,944 | 5,240 |
| Wall metal `steel-304l` | 93.8 | 209.6, 250.6 | 215 | 0.66 | 1,189 | 2.27 | 0.55 | 0.82 | 0.32 | 9,944 | 4,633 |
| Damping baffles | 93.8 | 208.5, 249.3 | 221 | 0.66 | 836 | 2.35 | 0.67 | 0.82 | 0.16 | 9,919 | 5,116 |
| Damping cavities | 93.7 | 208.6, 249.4 | 217 | 0.66 | 829 | 2.34 | 0.66 | 0.82 | 0.21 | 9,923 | 4,984 |
| Damping baffles and cavities | 93.7 | 207.6, 248.2 | 223 | 0.66 | 830 | 2.34 | 0.66 | 0.82 | 0.11 | 9,898 | 5,207 |
| Inducers fitted | 93.8 | 209.6, 250.6 | 209 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 12,430 | 5,053 |
| Build conventional | 93.8 | 209.6, 250.6 | 134 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 9,944 | 5,974 |
| Build light | 93.8 | 209.6, 250.6 | 71 | 0.66 | 835 | 2.35 | 0.67 | 0.82 | 0.32 | 9,944 | 8,137 |

## 3.5 Calculated figures

These are the figures `settle` and `design` work out ([technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation)). They hold for full thrust and design inlet pressures. The names in the first column may stand in `[work]` and `full_scale` expressions. All are the calculation's own numbers, never the agency's estimate with its band.

| Figure | Unit | Shown as | Model | Supplied engine |
|---|---|---|---|---|
| `thrust` | kN | Thrust at sea level, turbine exhaust included | PRP-M1, M3 | 93.8 |
| `thrust_vacuum` | kN | Thrust in vacuum | PRP-M3 | 112.1 |
| `specific_impulse` | s | Specific impulse at sea level | PRP-M3 | 209.6 |
| `specific_impulse_vacuum` | s | Specific impulse in vacuum | PRP-M3 | 250.6 |
| `total_flow` | kg/s | All propellant | PRP-M3 | 45.6 |
| `oxygen_flow` | kg/s | Oxygen | PRP-M3 | 25.4 |
| `fuel_flow` | kg/s | Alcohol | PRP-M3 | 19.6 |
| `turbine_flow` | kg/s | Peroxide | PRP-M5 | 0.656 |
| `dry_mass` | kg | Dry mass, without sensors | PRP-M4 | 215 |
| `peroxide_mass` | kg | Peroxide aboard | `turbine_flow` × `peroxide_time` | 49.2 |
| `length` | m | Injector to nozzle exit | PRP-M6 | 0.747 |
| `chamber_length` | m | Injector to throat | PRP-M6 | 0.389 |
| `chamber_diameter` | m | Chamber, inside | throat × √contraction ratio | 0.416 |
| `exit_diameter` | m | Nozzle exit, inside | throat × √area ratio | 0.480 |
| `chamber_area` | m² | Hot wall above the throat | PRP-M6 | 0.490 |
| `nozzle_area` | m² | Hot wall below the throat | PRP-M6 | 0.438 |
| `coolant_gap` | mm | Width of the coolant passage at the throat | PRP-M6 | 1.98 |
| `wall_temperature` | K | Hot side of the throat wall | PRP-M6 | 835 |
| `wall_needed` | mm | Thinnest wall that holds at that temperature | PRP-M6 | 2.35 |
| `heat_flux` | MW/m² | Heat into the throat wall | PRP-M6 | 8.66 |
| `burnout_flux` | MW/m² | Flux at which the coolant film breaks | PRP-M6 | 12.99 |
| `coolant_temperature` | K | Alcohol leaving the passage | PRP-M6 | 350 |
| `coolant_boiling` | K | Its boiling point there | PRP-M17 | 469 |
| `oxygen_pump_pressure` | bar | Oxygen pump outlet | PRP-M5 | 20.9 |
| `fuel_pump_pressure` | bar | Alcohol pump outlet | PRP-M5 | 26.0 |
| `pump_power` | kW | Both pumps | PRP-M5 | 133 |
| `pump_speed` | rad/s, shown in rpm | Shaft speed | PRP-M8 | 1,041 (9,944 rpm) |
| `oxygen_inlet_needed` | bar | Lowest pressure at the oxygen inlet without cavitation | PRP-M8 | 1.44 |
| `fuel_inlet_needed` | bar | The same for alcohol | PRP-M8 | 1.19 |
| `chug_limit` | share | Lowest thrust without chugging | PRP-M9 | 0.82 |
| `tone_frequency` | Hz | First tone across the chamber | PRP-M10 | 1,545 |
| `tone_index` | | How strongly the injector drives it | PRP-M10 | 0.32 |
| `separation_margin` | | Pressure at the nozzle edge over the pressure at which the jet leaves the wall, at sea level | PRP-M3 | 3.20 |
| `injector_holes` | | Holes in the injector | PRP-M10 | 101 |
| `sensor_count` | | Sensors fitted | this document, 3.9 | 21 |

`pump_speed` is the highest speed that leaves 1.3 times the needed suction margin on the tighter of the two inlets at `pump_inlet_pressure`.

## 3.6 Results the player can type

The player may type the result in the first column. The Bench solves for the value beside it, rounds that to its step, and shows the result that comes out. Any of them can be held through later edits (BEN 2.4).

| Type this | Solves | Written in a draft as |
|---|---|---|
| Thrust at sea level | `throat_diameter` | `throat_diameter = "thrust = 120 kN"` gives 271.5 mm and 120.0 kN |
| Exit diameter | `area_ratio` | `area_ratio = "exit_diameter = 0.6 m"` gives 6.25 |
| Chamber length, injector to throat | `characteristic_length` | `characteristic_length = "chamber_length = 0.5 m"` gives 1.33 m |

When several are held, they are solved in this order. The exit and the chamber length depend on the throat, and the thrust depends on both. So the calculation goes through all three again until no value moves by a whole step, at most 20 times. If it hasn't settled then, the reason is `results-do-not-agree`.

## 3.7 When no engine closes

A design closes when every part of it can be made and the calculation has an answer. It doesn't have to be good. These are the only reasons for "no engine closes", with the words the Bench uses. `{…}` is a figure. Several can hold at once, and then they stand in this order.

| Reason | When | What the Bench says | Example, from the supplied engine |
|---|---|---|---|
| `passage-too-narrow` | `coolant_gap` under 0.5 mm | The coolant passage at the throat would be {gap} mm wide. Nothing under 0.5 mm can be made. | throat 30 mm; or coolant 60 m/s |
| `coolant-boils-away` | `coolant_temperature` above `coolant_boiling` | The alcohol would boil before it leaves the wall: it reaches {temperature} K and boils at {boiling} K. | throat 50 mm |
| `chamber-too-short` | The cone from chamber to throat holds more than the characteristic length allows | A chamber this wide needs a characteristic length of at least {length} m for the cone to its throat alone. | throat 600 mm, contraction ratio 5, characteristic length 0.6 m |
| `too-few-holes` | `injector_holes` under 12 | The injector would have {holes} holes. It takes 12 to spread the flame. | throat 80 mm, holes of 8 mm |
| `no-wall-holds` | `wall_thickness` is `auto` and no wall up to 10 mm holds | No wall of this metal holds the coolant: a thicker one gets too hot. | chamber pressure 25 bar |
| `out-of-range` | A held result needs a value outside its range | {result} needs a {value} of {number}, and the range ends at {limit}. | thrust 3,000 kN at 16 bar |
| `results-do-not-agree` | Held results that fight each other | These results can't all hold: {list}. | |

12 holes, 0.5 mm and 10 mm are first figures.

**The nearest design that closes.** Below the reason stands the nearest value of the number the player just changed that gives an engine, found by halving the distance to its last good value: "The nearest throat that works is 82.7 mm." (that is where the twelfth hole fits) One action takes it.

A design past a limit is not one of these. It closes, it can be built, and it will teach something (BEN 2.5).

## 3.8 Controls

| Channel | Type | Range | Step | Default | Always on the Console | What it does |
|---|---|---|---|---|---|---|
| `start` | `command.guarded` | | | | yes | Runs the start sequence of PRP-M7 |
| `stop` | `command.guarded` | | | | yes | Closes the turbine valve, then the main valves |
| `throttle` | `command.setting` | 0.40 to 1.07 of rated chamber pressure | 0.01 | 1.00 | | The controller follows it at the rate of PRP-M7. Above 1.00 the engine wears faster, 1.7 times at 1.07 |
| `mixture_trim` | `command.setting` | −0.10 to 0.10 of the mixture ratio | 0.01 | 0 | | More oxygen or more alcohol |
| `igniter_delay` | `command.setting` | −0.50 to 0.50 s | 0.01 s | −0.20 s | | When the igniter lights, counted from the first propellant in the chamber. Negative is before it |
| `main_valve_delay` | `command.setting` | 0 to 3.0 s | 0.1 s | 1.0 s | | When the main valves open, counted from the same moment |

The two delays can be set until the start command, and then hold. During the wait for the main valves the chamber gets 5% of its rated flow (PRP-M7). An igniter that lights behind that flow meets a chamber with unburned propellant in it. The pressure spike is 1.30 times rated 0.05 s behind, 1.68 times 0.07 s behind and 1.85 times 0.08 s behind. The sturdy chamber bursts at 1.8, times the strength of its unit. A main valve that opens before there is a flame is always fatal.

A setting that costs nothing to misuse would be a trap without a lesson. Both delays are on the Console because a real start is a sequence, and because the first hard start should be the player's own doing, with the times on record.

## 3.9 Readings

"Fitted" is what the supplied engine carries: 21 sensors. The player changes the count between the ends. A count is part of the block and touches no subsystem.

| Channel | Type | Shown as | Full scale | Fewest, most | Fitted |
|---|---|---|---|---|---|
| `chamber_pc` | `measure.pressure` | Chamber pressure | 1.25 × `chamber_pressure` | 1, 3 | 2 |
| `oxygen_flow` | `measure.flow` | Oxygen flow | 1.25 × figure | 0, 2 | 1 |
| `fuel_flow` | `measure.flow` | Alcohol flow | 1.25 × figure | 0, 2 | 1 |
| `pump_speed` | `measure.speed` | Pump speed | 1.25 × figure | 0, 3 | 1 |
| `oxygen_inlet` | `measure.pressure` | Oxygen pump inlet | 5 × `pump_inlet_pressure` | 0, 2 | 1 |
| `fuel_inlet` | `measure.pressure` | Alcohol pump inlet | 5 × `pump_inlet_pressure` | 0, 2 | 1 |
| `oxygen_pump_outlet` | `measure.pressure` | Oxygen pump outlet | 1.25 × `oxygen_pump_pressure` | 0, 2 | 1 |
| `fuel_pump_outlet` | `measure.pressure` | Alcohol pump outlet | 1.25 × `fuel_pump_pressure` | 0, 2 | 1 |
| `oxygen_manifold` | `measure.pressure` | Oxygen at the injector | 1.25 × `oxygen_pump_pressure` | 0, 2 | 1 |
| `fuel_manifold` | `measure.pressure` | Alcohol at the injector | 1.25 × `oxygen_pump_pressure` | 0, 2 | 1 |
| `turbine_temp` | `measure.temperature` | Turbine inlet | 900 K | 0, 2 | 1 |
| `throat_wall_temp` | `measure.temperature` | Throat wall | 1300 K | 0, 3 | 1 |
| `nozzle_wall_temp` | `measure.temperature` | Nozzle wall | 1300 K | 0, 3 | 1 |
| `coolant_temp` | `measure.temperature` | Coolant leaving the wall | 600 K | 0, 2 | 1 |
| `pump_temp` | `measure.temperature` | Pump metal | 350 K | 0, 2 | 1 |
| `vibration` | `measure.vibration` | Vibration, root mean square | 100 g | 0, 3 | 1 |
| `peroxide_level` | `measure.level` | Peroxide, share of full | 1 | 0, 1 | 1 |
| `oxygen_valve` | `measure.position` | Main oxygen valve, share open | 1 | 0, 1 | 1 |
| `fuel_valve` | `measure.position` | Main alcohol valve, share open | 1 | 0, 1 | 1 |
| `turbine_valve` | `measure.position` | Turbine valve, share open | 1 | 0, 1 | 1 |

- **`g` is standard gravity,** `g0` in the units of the files.
- **All need power.** An engine has no instrument that works without it.
- **How well a sensor measures** is PRP-M18 and document 10, and isn't in the file.
- **Bearing temperature is not offered,** because the simulation doesn't compute one. A bearing near its end shows in the vibration.
- **Taking a sensor off costs nothing on the sheet and something in the Record.** The band of a figure nobody measures doesn't narrow, and a failure that only that sensor could see ends in "not known" (BEN 5.5).

All channels work in `live` only, except the temperatures and `peroxide_level`, which also work in `coast` and `campaign`.

## 3.10 Work

Hours of one person's labor at quality level C, which is a factor of 1 (FLR-M6). First figures. [BEN 1.9](01-articles.md#19-work) says how hours become days, and 5.6 gives the total of a firing.

```toml
[constants]
wall_work     = { by = "wall_material", nickel = 1.0, copper-chromium = 1.4, steel-304l = 0.7 }
damping_work  = { by = "damping", none = 1.0, baffles = 1.25, cavities = 1.1, baffles-and-cavities = 1.35 }
inducer_work  = { by = "inducers", none = "0 h", fitted = "200 h" }
build_work    = { by = "build", sturdy = 0.8, conventional = 1.0, light = 1.4 }

[work.build]
chamber  = "= (400 h + 1000 h * chamber_area / 1 m^2 + 2 h * injector_holes) * damping_work * build_work"
nozzle   = "= (150 h + 800 h * nozzle_area / 1 m^2) * build_work"
cooling  = "= (250 h + 900 h * (chamber_area + nozzle_area) / 1 m^2) * wall_work * build_work"
pumps    = "= (600 h + 400 h * sqrt(pump_power / 10 kW) + inducer_work) * build_work"
valves   = "= (400 h + 40 h * sqrt(total_flow / 1 kg/s)) * build_work"
assembly = "= 400 h + 8 h * sensor_count"

[work.mount]
mount     = "= 120 h"                     # once, when this engine goes onto the stand

[work.firing]
check_out = "= 4 h * sensor_count"

[work.turnaround]
read_data = "= 2 h * sensor_count"
inspect   = "= 30 h * (chamber_area + nozzle_area) / 1 m^2"
refit     = "= 60 h"                      # igniter, starting charge, seals
```

For the supplied engine: chamber 874 h, nozzle 400 h, cooling 868 h, pumps 1,647 h, valves 536 h, assembly 568 h, together 4,893 h.

The entries of `[work.build]` have the names of the subsystems, plus `assembly`, because a new block pays for new drawings and tools only where it changed (BEN 1.9).

## 3.11 What is drawn

The drawing on the Bench, the engine on the stand and the physics use one contour, so a dimension on the drawing is the number the simulation used. The geometry of each part belongs to `helio-shape`. The family file has at least these parts:

| Part of `[shape]` | Subsystem | Follows |
|---|---|---|
| `injector` | chamber | `throat_diameter`, `contraction_ratio`. Plate, dome and thrust mount |
| `chamber` | chamber | `throat_diameter`, `contraction_ratio`, `characteristic_length`. A cylinder and a cone of 30° to the throat (PRP-M6) |
| `bell` | nozzle | `throat_diameter`, `area_ratio`, `bell_length`. The parabola of PRP-M6 |
| `jacket` | cooling | The outside of chamber and bell, `wall_thickness`, an outer wall of `steel-304l`, and the ring where the coolant enters at the exit |
| `turbopump` | pumps | `chamber_pressure`, `throat_diameter`, `pump_inlet_pressure` |
| `peroxide_tank` | pumps | `chamber_pressure`, `throat_diameter`, `peroxide_time` |
| `lines` | valves | `chamber_pressure`, `throat_diameter`. Main valves, lines, controller box |

A part may use only parameters that touch its subsystem ([technical design 06, 7.1](../../tech/06-content-and-assets.md#71-family-files)), and this table does.

**Dimensions on the drawing.** Six can be dragged: throat, chamber and exit diameter, chamber length, bell length and wall thickness. Dragging the chamber's diameter changes `contraction_ratio`, and the others change what 3.6 and 3.3 say. Length overall and coolant passage are shown and can't be dragged, because they follow.

## 3.12 Ten designs to test against

A second program has to reproduce these. A is the supplied engine. The others change only what the first table says, and `auto` is the wall of 3.3.

| Design | Differs from the supplied engine in |
|---|---|
| A | nothing |
| B | `chamber_pressure` 20 bar, wall `auto` |
| C | `throat_diameter` 120 mm |
| D | `throat_diameter` 300 mm, `area_ratio` 6, wall `auto` |
| E | `chamber_pressure` 30 bar, `wall_material` `copper-chromium`, `coolant_speed` 24 m/s, wall `auto` |
| F | `wall_material` `steel-304l`, wall `auto` |
| G | `orifice_diameter` 2.5 mm, `damping` `baffles` |
| H | `build` `light`, `inducers` `fitted` |
| I | `build` `conventional`, `mixture_ratio` 1.10, `contraction_ratio` 2, `characteristic_length` 0.8 m |
| J | `bell_length` 1.0, `film_cooling` 0, `injector_drop` 0.35, `damping` `cavities` |

| Figure | A | B | C | D | E | F | G | H | I | J |
|---|---|---|---|---|---|---|---|---|---|---|
| Thrust at sea level, kN | 93.8 | 122.1 | 23.4 | 140.8 | 193.4 | 93.8 | 93.8 | 93.8 | 93.0 | 95.3 |
| Thrust in vacuum, kN | 112.1 | 140.4 | 28.0 | 183.8 | 211.7 | 112.1 | 112.1 | 112.1 | 111.4 | 113.7 |
| Specific impulse at sea level, s | 209.6 | 217.9 | 209.1 | 201.5 | 228.3 | 209.6 | 210.7 | 209.6 | 204.6 | 217.1 |
| Specific impulse in vacuum, s | 250.6 | 250.7 | 250.0 | 263.0 | 250.0 | 250.6 | 251.9 | 250.6 | 244.9 | 258.8 |
| Oxygen, kg/s | 25.41 | 31.71 | 6.35 | 39.71 | 47.41 | 25.41 | 25.28 | 25.41 | 23.92 | 24.92 |
| Alcohol, kg/s | 19.55 | 24.39 | 4.89 | 30.54 | 36.47 | 19.55 | 19.45 | 19.55 | 21.75 | 19.17 |
| Peroxide, kg/s | 0.656 | 1.013 | 0.169 | 1.024 | 2.492 | 0.656 | 0.653 | 0.656 | 0.698 | 0.698 |
| Dry mass, kg | 214.9 | 253.7 | 54.3 | 406.4 | 343.1 | 213.4 | 221.1 | 69.1 | 131.9 | 226.0 |
| Length, m | 0.747 | 0.747 | 0.540 | 1.052 | 0.747 | 0.747 | 0.747 | 0.747 | 0.781 | 0.836 |
| Exit diameter, m | 0.480 | 0.480 | 0.240 | 0.735 | 0.480 | 0.480 | 0.480 | 0.480 | 0.480 | 0.480 |
| Chamber diameter, m | 0.416 | 0.416 | 0.208 | 0.520 | 0.416 | 0.416 | 0.416 | 0.416 | 0.339 | 0.416 |
| Coolant passage, mm | 1.98 | 2.46 | 0.97 | 2.47 | 2.29 | 1.98 | 1.97 | 1.98 | 2.20 | 1.94 |
| Wall, mm | 2.5 | 3.1 | 2.5 | 3.1 | 3.2 | 2.3 | 2.5 | 2.5 | 2.5 | 2.5 |
| Wall needed, mm | 2.35 | 3.07 | 1.31 | 3.06 | 3.12 | 2.22 | 2.35 | 2.35 | 2.42 | 2.68 |
| Throat wall, K | 835 | 983 | 882 | 890 | 639 | 1148 | 834 | 835 | 834 | 859 |
| Heat flux, MW/m² | 8.66 | 9.71 | 9.72 | 8.06 | 16.20 | 7.32 | 8.63 | 8.66 | 8.60 | 9.16 |
| Flux over burnout | 0.67 | 0.75 | 0.75 | 0.62 | 0.99 | 0.56 | 0.66 | 0.67 | 0.66 | 0.70 |
| Coolant out, K | 350 | 348 | 384 | 350 | 345 | 350 | 350 | 350 | 348 | 356 |
| Oxygen pump outlet, bar | 20.9 | 26.1 | 20.9 | 20.9 | 39.1 | 20.9 | 20.9 | 20.9 | 21.3 | 22.5 |
| Alcohol pump outlet, bar | 26.0 | 30.7 | 27.2 | 25.9 | 50.9 | 26.0 | 26.0 | 26.0 | 26.5 | 28.0 |
| Pump power, kW | 133 | 205 | 34 | 207 | 505 | 133 | 132 | 133 | 142 | 142 |
| Pump speed, rpm | 9944 | 8902 | 19888 | 7955 | 7280 | 9944 | 9970 | 12430 | 9606 | 10042 |
| Oxygen inlet needs, bar | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.41 | 1.44 |
| Alcohol inlet needs, bar | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 0.57 | 1.22 | 1.19 |
| Chugs below, share of thrust | 0.82 | 0.78 | 0.82 | 0.82 | 0.70 | 0.82 | 0.82 | 0.82 | 0.94 | 0.64 |
| First tone, Hz | 1545 | 1550 | 3090 | 1236 | 1558 | 1545 | 1545 | 1545 | 1923 | 1559 |
| Tone index | 0.32 | 0.35 | 0.16 | 0.40 | 0.43 | 0.32 | 0.32 | 0.32 | 0.25 | 0.25 |
| Separation margin | 3.20 | 3.98 | 3.20 | 1.99 | 5.94 | 3.20 | 3.20 | 3.20 | 2.98 | 3.20 |
| Injector holes | 101 | 113 | 25 | 158 | 138 | 101 | 402 | 101 | 103 | 84 |
| Work to build, h | 4893 | 5220 | 3249 | 6526 | 6487 | 4632 | 5710 | 8417 | 5950 | 5110 |

Three of them are past a limit, on purpose. E has a tone index over 0.40 and a flux over 0.85 of burnout. F has a wall too hot for steel. J has a wall thinner than it needs.
