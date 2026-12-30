# 03 The liquid engine

Family `base.liquid-engine`, schema `family.engine/1`, file `packs/base/families/engine/liquid-engine.family.toml`. Status: `flown`. The agency owns this family from the first minute, and Heritage on one small engine with it (GDD 3.3).

The physics and every formula are in [simulation document 02](../../simulation/02-propulsion.md), under the `PRP-M` numbers that appear below. All results come from [check_engine_and_tank.py](checks/check_engine_and_tank.py).

## 3.1 Five subsystems

| Id | Shown as | What is in it |
|---|---|---|
| `chamber` | Chamber | Injector plate with its dome, igniter, thrust mount |
| `nozzle` | Nozzle | The bell's forming, and the ring at its exit |
| `cooling` | Cooling | The hot wall from the injector to the exit, the passage around it and the outer wall |
| `pumps` | Pumps | Both pumps, the turbine, and its peroxide with tank and catalyst |
| `valves` | Valves | Main valves, lines, mixture valve and controller |

The hot wall belongs to `cooling` alone, all the way down, because its metal and its thickness are chosen for the coolant. So another metal leaves the Heritage of the injector and of the bell as it is.

## 3.2 Choices

A choice with one name is a fixed line on the Bench, not a menu. The file names only what works today ([technical design 06, 7.1](../../tech/06-content-and-assets.md#71-family-files)). Asked what a value is, the Bench answers with the sentence under "What it is", here and in 3.3, 4.2 and 4.3.

| Id | Shown as | What it is | Names at the Stand (default first) | Touches | What it trades |
|---|---|---|---|---|---|
| `propellants` | Propellants | What the engine burns | `lox-ethanol75` | all | One name for now |
| `cycle` | Drive | What turns the pumps | `peroxide-turbine` | all | One name for now |
| `cooling` | Cooling | What keeps the wall from melting | `regenerative` | all | One name for now. The alcohol flows once along the wall before it burns |
| `injector` | Injector | How the propellants are sprayed in. Here two jets of the same liquid strike each other | `like-on-like` | chamber | One name for now |
| `wall_material` | Wall metal | The metal between the flame and the alcohol | `nickel`, `copper-chromium`, `steel-304l` | cooling | Copper runs 280 K cooler, but reaches burnout sooner and takes 1.4 times the work on the cooling. Steel takes 0.7 times that work and runs 330 K hotter, so it suits pressures below about 13 bar with the supplied wall, and 15 with `auto` |
| `damping` | Damping | Fins on the injector, or small chambers in the wall, that keep the gas from ringing | `none`, `baffles`, `cavities`, `baffles-and-cavities` | chamber | They divide the tone index by 2, 1.5 and 3 and cost specific impulse, mass and work |
| `inducers` | Inducers | A screw ahead of each pump that lifts the pressure a little first | `none`, `fitted` | pumps | Pumps that turn a quarter faster and weigh less, for 160 hours of work. At the same speed they get by with 1.43 bar at the inlet in place of 1.57, because boiling oxygen sets the floor |
| `build` | Build | How much metal stands between the load and the breaking point | `sturdy`, `conventional`, `light` | all | Mass against strength and work: see below |

| `build` | Mass factor | Bursts at, times rated pressure | Pump speed limit, times rated | Work factor | Dry mass of the supplied design |
|---|---|---|---|---|---|
| `sturdy` | 1.6 | 1.8 | 1.20 | 0.8 | 234 kg |
| `conventional` | 1.0 | 1.5 | 1.15 | 1.0 | 216 kg |
| `light` | 0.53 | 1.35 | 1.10 | 1.4 | 114 kg |

"Bursts at" is the rated strength, which 99 of 100 sound chambers exceed. The average one holds 1.09 times as much (FLR-M4).

**Why `conventional` saves so little here.** Its mass factor is that of later engines, and they differ from the supplied one in three more ways (PRP-M4). The engines of their fit have larger bells, so the fit counts an area ratio under 8 as 8, and a small bell saves little. Their lines and valves lose more pressure, so the pumps push harder, take 8% more peroxide and ask for a thicker wall at the throat. And their hot wall is made of thin tubes, while every engine at the Stand has two plain walls, which weigh more. `light` pays the same three prices. A wall of tubes is a later name ([6.4](06-checks-and-open-points.md#64-later-names)).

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

`wall_thickness` is the only number here that can be `auto`: the thinnest wall that holds the coolant's pressure with a factor of 1.4 (PRP-M6). The line on the sheet, `wall-strength`, is judged without that factor, so an engine with an `auto` wall uses about 71% of its limit, and room for the band is left. Its default is the number 2.5 mm, because the supplied engine is a design that exists. When the player changes anything else, the Bench offers `auto` beside the wall and doesn't switch to it by itself.

**What each number is in the metal, and its price both ways.** A number whose price one way is only felt in flight says so on the Bench.

| Number | What it is | Turn it up | Turn it down |
|---|---|---|---|
| Chamber pressure | The pressure at which the propellants burn | More thrust, better specific impulse at sea level. A hotter wall, more peroxide, more mass, closer to a tone | Cooler and lighter. Less thrust, poor specific impulse at sea level, chugs at a higher throttle |
| Throat | The narrowest place, through which all the gas leaves | Thrust grows with its area. So do mass, work and the tone index | Small, cheap and quiet. The passage gets too narrow and the coolant hotter |
| Area ratio | The area of the nozzle's exit over that of the throat | Better in vacuum. Worse at sea level, heavier, and above about 11 the jet leaves the wall at 16 bar | Lighter. Worse in vacuum, which a stand at sea level doesn't show |
| Mixture ratio | Kilograms of oxygen for each kilogram of alcohol | More oxygen for each kilogram of alcohol. Best near 1.3, so both ways cost specific impulse | The same. It also decides which tank runs dry first |
| Contraction ratio | The chamber's cross-section over that of the throat | A short, wide chamber. A higher tone index | A long, slim chamber with more wall to cool, and slightly harder work for the pumps |
| Characteristic length | The chamber's volume over the area of the throat. It sets how long the gas has to burn | Burns more completely and throttles deeper. Longer, heavier, warmer coolant | Shorter and lighter. Burns less completely, and chugs sooner |
| Bell length | The nozzle's length over that of a plain cone of 15° | More thrust from the same flow. Longer and heavier, more work | The reverse |
| Film cooling | The share of the alcohol that is sprayed along the wall to keep the flame off it | A cooler wall. Each hundredth costs 0.47 s of specific impulse | A hotter wall, a better engine. The supplied 10% is the cautious choice of a first engine, and a player who has seen the throat's reading can go lower |
| Wall | The thickness of the metal between the flame and the alcohol at the throat | Holds more pressure, but **runs hotter**, about 110 K for each millimeter of nickel | Cooler, until the coolant's pressure pushes it in |
| Coolant speed | How fast the alcohol runs past the throat | Farther from burnout, and **no cooler**: the alcohol boils at the wall and holds it at its boiling point. A higher jacket pressure, so a thicker wall, heavier pumps and more peroxide | Less load on pumps and wall, closer to burnout |
| Injector holes | The width of the holes that spray the propellants | Coarse spray: steadier, fewer holes to drill, burns less well | Fine spray: burns better, sings, hundreds of holes |
| Injector drop | The pressure lost through those holes | Throttles deeper without chugging. The pumps work harder, and the tone index rises | Easier on the pumps, and chugs even at full thrust below 0.20 |
| Lowest inlet pressure | The least pressure the pumps are built to draw from | Faster, lighter pumps, up to about 2.7 bar. From there on the shape of the pump wheel sets the speed, and the mass hardly falls. The tanks have to supply that pressure | Slow, heavy pumps that drink from a nearly empty tank |
| Peroxide aboard | How many seconds of full thrust the turbine has gas for | Longer runs. Mass that a rocket has to lift | The engine stops when it is gone |

The Bench shows a figure's reason when asked. For the wall that is: "The hot side is hotter because the heat has farther to go". Players expect the opposite, and it is the first thing about cooling that this engine teaches.

## 3.4 What single changes do

The supplied engine with one value changed and nothing else, the wall still 2.5 mm. "Flux over burnout" may reach 0.85. "Wall needed" has the factor 1.4 in it, so a wall somewhat thinner still holds. "Chugs below" is a share of the rated chamber pressure, like the throttle. It isn't a share of thrust: at sea level 83% of the pressure gives 80% of the thrust.

| Change | Thrust, kN | Specific impulse, sea and vacuum, s | Dry mass, kg | Peroxide, kg/s | Throat wall, K | Wall needed, mm | Flux over burnout | Chugs below | Tone index | Pump speed, rpm | Work, h |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Supplied** | 93.8 | 209.6, 250.6 | 234.1 | 0.656 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 9,944 | 4,893 |
| Chamber pressure 13 bar | 72.6 | 199.9, 250.3 | 220.9 | 0.443 | 782 | 2.04 | 0.58 | 0.87 | 0.283 | 11,023 | 4,648 |
| Chamber pressure 20 bar | 122.1 | 217.9, 250.7 | 247.0 | 1.012 | 901 | 2.85 | 0.77 | 0.78 | 0.349 | 8,902 | 5,219 |
| Chamber pressure 25 bar | 157.6 | 224.5, 250.6 | 262.9 | 1.570 | 974 | 3.59 | 0.89 | 0.74 | 0.389 | 7,969 | 5,625 |
| Chamber pressure 30 bar | 193.2 | 228.7, 250.4 | 287.2 | 2.255 | 1,039 | 4.44 | 0.99 | 0.70 | 0.425 | 7,280 | 6,029 |
| Throat 120 mm | 23.4 | 209.1, 250.0 | 71.7 | 0.170 | 880 | 1.32 | 0.74 | 0.83 | 0.157 | 19,888 | 3,250 |
| Throat 200 mm | 65.1 | 209.5, 250.5 | 174.0 | 0.459 | 847 | 2.01 | 0.69 | 0.83 | 0.261 | 11,933 | 4,299 |
| Throat 300 mm | 146.6 | 209.7, 250.7 | 344.6 | 1.019 | 823 | 2.87 | 0.64 | 0.83 | 0.391 | 7,955 | 5,872 |
| Area ratio 3 | 93.8 | 209.8, 240.5 | 216.6 | 0.654 | 836 | 2.33 | 0.67 | 0.83 | 0.313 | 9,944 | 4,689 |
| Area ratio 6 | 90.1 | 201.3, 262.8 | 279.3 | 0.659 | 836 | 2.38 | 0.67 | 0.83 | 0.313 | 9,944 | 5,312 |
| Area ratio 10 | 77.4 | 173.1, 275.5 | 344.0 | 0.661 | 836 | 2.40 | 0.67 | 0.83 | 0.313 | 9,944 | 6,178 |
| Mixture ratio 1.1 | 93.0 | 206.4, 247.1 | 231.6 | 0.672 | 831 | 2.31 | 0.66 | 0.83 | 0.310 | 9,646 | 4,910 |
| Mixture ratio 1.5 | 93.8 | 208.3, 249.0 | 237.3 | 0.651 | 830 | 2.38 | 0.66 | 0.82 | 0.318 | 9,618 | 4,889 |
| Contraction ratio 2 | 93.8 | 209.5, 250.5 | 240.5 | 0.682 | 838 | 2.52 | 0.67 | 0.83 | 0.256 | 9,944 | 5,016 |
| Contraction ratio 4 | 93.8 | 209.6, 250.6 | 232.3 | 0.648 | 835 | 2.31 | 0.67 | 0.83 | 0.362 | 9,944 | 4,849 |
| Characteristic length 0.8 m | 93.8 | 207.8, 248.5 | 225.3 | 0.659 | 838 | 2.34 | 0.67 | 0.93 | 0.313 | 9,902 | 4,765 |
| Characteristic length 1.4 m | 93.8 | 211.1, 252.3 | 251.8 | 0.657 | 835 | 2.40 | 0.67 | 0.69 | 0.313 | 9,980 | 5,156 |
| Bell length 0.6 | 89.9 | 201.0, 242.0 | 215.7 | 0.653 | 836 | 2.33 | 0.67 | 0.83 | 0.313 | 9,944 | 4,744 |
| Bell length 1.0 | 95.4 | 213.1, 254.1 | 246.7 | 0.661 | 836 | 2.40 | 0.67 | 0.83 | 0.313 | 9,944 | 5,023 |
| Film cooling 0 | 93.6 | 214.6, 256.6 | 233.0 | 0.641 | 860 | 2.41 | 0.71 | 0.82 | 0.313 | 10,069 | 4,873 |
| Film cooling 0.18 | 93.6 | 206.1, 246.5 | 234.7 | 0.665 | 810 | 2.30 | 0.62 | 0.84 | 0.313 | 9,872 | 4,905 |
| Wall 1.5 mm | 93.8 | 209.6, 250.6 | 210.3 | 0.656 | 710 | 2.14 | 0.73 | 0.83 | 0.313 | 9,944 | 4,893 |
| Wall 4 mm | 93.8 | 209.6, 250.6 | 269.8 | 0.657 | 993 | 2.70 | 0.60 | 0.83 | 0.313 | 9,944 | 4,893 |
| Coolant speed 8 m/s | 93.7 | 209.7, 250.8 | 226.9 | 0.592 | 829 | 1.77 | 0.92 | 0.83 | 0.313 | 9,944 | 4,834 |
| Coolant speed 20 m/s | 93.9 | 209.4, 250.3 | 244.4 | 0.746 | 844 | 3.17 | 0.58 | 0.83 | 0.313 | 9,944 | 4,970 |
| Holes 2.5 mm | 93.8 | 211.7, 253.1 | 234.3 | 0.650 | 834 | 2.36 | 0.66 | 0.83 | 0.626 | 9,995 | 5,365 |
| Holes 8 mm | 93.8 | 208.1, 248.8 | 234.0 | 0.661 | 838 | 2.36 | 0.67 | 0.83 | 0.196 | 9,910 | 4,799 |
| Injector drop 0.18 | 93.7 | 209.7, 250.7 | 231.2 | 0.621 | 834 | 2.19 | 0.67 | 1.06 | 0.266 | 9,944 | 4,890 |
| Injector drop 0.35 | 93.8 | 209.5, 250.4 | 238.3 | 0.707 | 838 | 2.59 | 0.67 | 0.65 | 0.371 | 9,944 | 4,912 |
| Lowest inlet 1.3 bar | 93.8 | 209.6, 250.5 | 252.8 | 0.665 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 6,048 | 4,900 |
| Lowest inlet 2.4 bar | 93.7 | 209.7, 250.7 | 223.3 | 0.630 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 14,062 | 4,869 |
| Peroxide 30 s | 93.8 | 209.6, 250.6 | 233.5 | 0.656 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 9,944 | 4,893 |
| Peroxide 150 s | 93.8 | 209.6, 250.6 | 235.2 | 0.656 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 9,944 | 4,893 |
| Wall metal `copper-chromium` | 93.8 | 209.6, 250.6 | 261.3 | 0.656 | 553 | 1.45 | 0.80 | 0.83 | 0.313 | 9,944 | 5,240 |
| Wall metal `steel-304l` | 93.8 | 209.6, 250.6 | 236.0 | 0.656 | 1,161 | 2.24 | 0.53 | 0.83 | 0.313 | 9,944 | 4,633 |
| Damping baffles | 93.8 | 208.5, 249.3 | 241.1 | 0.660 | 837 | 2.36 | 0.67 | 0.83 | 0.157 | 9,919 | 5,116 |
| Damping cavities | 93.7 | 208.6, 249.4 | 236.6 | 0.659 | 830 | 2.34 | 0.66 | 0.83 | 0.209 | 9,923 | 4,984 |
| Damping baffles and cavities | 93.7 | 207.6, 248.2 | 243.6 | 0.662 | 831 | 2.34 | 0.66 | 0.83 | 0.104 | 9,898 | 5,207 |
| Inducers fitted | 93.8 | 209.6, 250.6 | 227.6 | 0.656 | 836 | 2.36 | 0.67 | 0.83 | 0.313 | 12,430 | 5,053 |
| Build conventional | 93.8 | 209.5, 250.4 | 215.5 | 0.712 | 840 | 2.75 | 0.67 | 0.83 | 0.313 | 9,944 | 6,034 |
| Build light | 93.8 | 209.5, 250.4 | 114.2 | 0.712 | 840 | 2.75 | 0.67 | 0.83 | 0.313 | 9,944 | 8,221 |

`peroxide_time` moves nothing in this table by itself. What is aboard follows it: 19.7 kg for 30 s and 98.5 kg for 150 s, where the supplied engine has 49.2. Its tank goes along, so the engine becomes 0.61 kg lighter and 1.02 kg heavier.

## 3.5 Calculated figures

These are the figures `settle` and `design` work out ([technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation)). They hold for full thrust and for rated inlets, which stand 1 bar above `pump_inlet_pressure` (PRP-M5). The names in the first column may stand in `[work]` and `full_scale` expressions, and in no other. All are the calculation's own numbers, never the agency's estimate with its band.

| Figure | Unit | Shown as | Model | Supplied engine |
|---|---|---|---|---|
| `thrust` | kN | Thrust at sea level, turbine exhaust included | PRP-M2, M5 | 93.8 |
| `thrust_vacuum` | kN | Thrust in vacuum | PRP-M2 | 112.1 |
| `specific_impulse` | s | Specific impulse at sea level | PRP-M2 | 209.6 |
| `specific_impulse_vacuum` | s | Specific impulse in vacuum | PRP-M2 | 250.6 |
| `total_flow` | kg/s | All propellant | PRP-M2 | 45.6 |
| `oxygen_flow` | kg/s | Oxygen | PRP-M2 | 25.4 |
| `fuel_flow` | kg/s | Alcohol | PRP-M2 | 19.5 |
| `turbine_flow` | kg/s | Peroxide | PRP-M5 | 0.656 |
| `dry_mass` | kg | Dry mass, without sensors | PRP-M4, and below | 234 |
| `peroxide_mass` | kg | Peroxide aboard | `turbine_flow` × `peroxide_time` | 49.2 |
| `length` | m | Injector to nozzle exit | PRP-M4, the contour | 0.747 |
| `chamber_length` | m | Injector to throat | PRP-M4, the contour | 0.389 |
| `chamber_diameter` | m | Chamber, inside | throat × √contraction ratio | 0.416 |
| `exit_diameter` | m | Nozzle exit, inside | throat × √area ratio | 0.480 |
| `chamber_area` | m² | Hot wall above the throat | PRP-M4, the contour | 0.490 |
| `nozzle_area` | m² | Hot wall below the throat | PRP-M4, the contour | 0.438 |
| `coolant_gap` | mm | Width of the coolant passage at the throat | PRP-M6 | 1.98 |
| `wall_temperature` | K | Hot side of the throat wall | PRP-M6 | 836 |
| `wall_needed` | mm | Thinnest wall that holds at that temperature with a factor of 1.4, and at least 1 mm. Typed walls don't change it by themselves, only through the temperature | PRP-M6 | 2.36 |
| `wall_load` | bar | What the coolant pushes on the throat wall with, over the gas inside | PRP-M6 | 16.9 |
| `wall_holds` | bar | What this wall holds at its temperature, without the factor | PRP-M6 | 25.1 |
| `outer_wall` | mm | Outer wall at the throat | PRP-M4 | 1.0 |
| `heat_flux` | MW/m² | Heat into the throat wall | PRP-M6 | 8.68 |
| `burnout_flux` | MW/m² | Flux at which the coolant film breaks | PRP-M6 | 12.99 |
| `coolant_temperature` | K | Alcohol leaving the passage. It enters at 293 K | PRP-M6 | 350 |
| `coolant_boiling` | K | Its boiling point there | PRP-M17 | 469 |
| `oxygen_pump_pressure` | bar | Oxygen pump outlet | PRP-M5 | 20.9 |
| `fuel_pump_pressure` | bar | Alcohol pump outlet | PRP-M5 | 26.0 |
| `pump_power` | kW | Both pumps | PRP-M5 | 133 |
| `pump_speed` | rad/s, shown in rpm | Shaft speed | PRP-M8 | 1,041 (9,944 rpm) |
| `oxygen_inlet_needed` | bar | Lowest pressure at the oxygen inlet without cavitation | PRP-M8 | 1.44 |
| `fuel_inlet_needed` | bar | The same for alcohol | PRP-M8 | 1.19 |
| `chug_limit` | share | Lowest chamber pressure without chugging, share of the rated one | PRP-M9 | 0.83 |
| `tone_frequency` | Hz | First tone across the chamber | PRP-M10 | 1,562 |
| `tone_index` | | How strongly the injector drives it | PRP-M10 | 0.313 |
| `separation_margin` | | Pressure at the nozzle edge over the pressure at which the jet leaves the wall, at sea level | PRP-M3 | 3.20 |
| `injector_holes` | | Holes in the injector | below | 101 |
| `sensor_count` | | Sensors fitted | this document, 3.9 | 21 |

These need a word that document 02 doesn't have:

- **`pump_speed`** is the lowest of the limits of PRP-M8 for the two pumps, which share a shaft: 1.3 times the needed suction margin at `pump_inlet_pressure`, the shape of the wheel, and 100,000 rpm. Oxygen and alcohol at the inlets have vapor pressures of 1.013 and 0.056 bar.
- **`injector_holes`** counts both propellants, in holes of one size: for each, its flow over $0.8\sqrt{2\rho\,\Delta p}$ times the area of one hole, with $\Delta p$ the `injector_drop` times the chamber pressure. The sum is rounded for display only. The reason `too-few-holes` compares the unrounded number.
- **The gas** is the one PRP-M2 names for each model. The heat into the wall takes the gas in the core of the chamber, at `mixture_ratio` over 1 less the film's share. The 0.02 that cavities take counts as film. Chug, tone, the spike of a late igniter and the separation margin take one gas at `mixture_ratio`.
- **The alcohol in the passage** counts at every temperature with 856 kg/m³, 9 × 10⁻⁴ Pa s, 0.25 W/(m K) and 3,200 J/(kg K). The cold side of the wall is 5 K above the boiling point at the pump's pressure, or at what PRP-M6 gives for alcohol halfway between inlet and outlet, whichever is lower. With the values of the liquid's file at the mean temperature instead, the supplied engine's outlet would be 346 K instead of 350 and its wall 0.2 K hotter. Over 14 designs the outlet falls by 3 to 8 K, the pump's pressure moves by at most 0.8% and the mass by 0.6 kg. The wall moves by at most 0.3 K where the alcohol boils on it. It gets 7 to 10 K hotter where nothing boils, which takes a low chamber pressure and fast alcohol, such as 10 bar and 25 m/s.
- **`dry_mass`** is the mass of PRP-M4: its fit, times what the drawn walls and pumps change, times the injector parts. The default engine that it is compared with has the throat, chamber pressure, area ratio and metal of the drawing, and with them nearly its thrust. Its walls are two plain ones for `sturdy`, and 1 mm in tubes for the other builds. The peroxide tank for 75 s is part of the fit. A larger or smaller one adds or takes off 27 kg for each cubic meter of peroxide, at 1,318 kg/m³ (first figure). Sensors are on the sheet as `instruments`.

## 3.6 Results the player can type

The player may type the result in the first column. The Bench solves for the value beside it, rounds that to its step, and shows the result that comes out. Any of them can be held through later edits ([2.4](02-the-bench.md#24-asking-for-a-result)).

| Type this | Solves | Written in a draft as |
|---|---|---|
| Thrust at sea level | `throat_diameter` | `throat_diameter = "thrust = 120 kN"` gives 271.5 mm and 120.0 kN |
| Exit diameter | `area_ratio` | `area_ratio = "exit_diameter = 0.6 m"` gives 6.25 |
| Chamber length, injector to throat | `characteristic_length` | `characteristic_length = "chamber_length = 0.5 m"` gives 1.33 m |

When several are held, they depend on each other: the exit and the chamber length on the throat, and the thrust on both. The first two follow from the throat by a formula. So they go along, unrounded, while the throat is sought for the thrust, until no value moves by more than a hundredth of its step. Only then is each rounded, once. The search starts from the defaults and not from what is on the screen, so the same draft gives the same values however the player got there ([technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation)). While they are solved, a wall on `auto` counts as its default of 2.5 mm, because the thrust feels the wall by a few newtons. It is sized afterward, and the thrust shown is the one with the sized wall.

Two more examples. All three at once, a thrust of 230 kN, an exit of 1.1 m and a chamber of 0.7 m, give 394.5 mm, 7.78 and 1.83 m. A thrust of 338.0 kN with an exit of 1.358 m gives 480.0 mm and 8.00.

**How the throat is sought.** The thrust at sea level is almost a straight line over the square of the throat. That holds for a given area ratio, where the push of the outside air on the exit grows with the same square, and for a given exit, where it doesn't change. So a secant along that line needs five to seven steps for each example here, and seven for a thrust of 200 N. One step is one engine worked out. Any other search will do that finds the same value within 60. Two ways won't. A search along the logarithm of the thrust has no beginning, because the first engine can have less than none: the default throat behind an exit of 1.358 m gives −14.1 kN. And throat and area ratio solved one after the other, in turns, may never come to rest. The wider the nozzle is for its pressure, the more thrust it loses to its exit and the slower the turns get: for a throat of 300 mm at 16 bar they rest after 29 rounds with an area ratio of 12, and never with 16. An end of the range counts as the answer only when the search has settled there.

## 3.7 When no engine closes

A design closes when every part of it can be made and the calculation has an answer. It doesn't have to be good. These are the only reasons for "no engine closes", with the words the Bench uses. `{…}` is a figure. Several can hold at once, and then they stand in this order.

| Reason | When | What the Bench says | Example, from the supplied engine |
|---|---|---|---|
| `passage-too-narrow` | `coolant_gap` under 0.5 mm | The coolant passage at the throat would be {gap} mm wide. Nothing under 0.5 mm can be made. | throat 50 mm; or coolant 60 m/s |
| `coolant-boils-away` | `coolant_temperature` above `coolant_boiling` | The alcohol would boil before it leaves the wall: it reaches {temperature} K and boils at {boiling} K. | throat 30 mm |
| `chamber-too-short` | The cone from chamber to throat holds more than the characteristic length allows | A chamber this wide needs a characteristic length of at least {length} m for the cone to its throat alone. | throat 600 mm, contraction ratio 5, characteristic length 0.6 m |
| `too-few-holes` | `injector_holes` under 12 | The injector would have {holes} holes. It takes 12 to spread the flame. | holes of 8 mm, then a throat of 80 mm |
| `inlet-too-high` | `pump_inlet_pressure` above half of `chamber_pressure` (PRP-M8) | Pumps for this chamber can't be built for an inlet above {limit} bar, half the chamber pressure. | chamber pressure 10 bar, then a lowest inlet of 6 bar |
| `no-wall-holds` | `wall_thickness` is `auto` and no wall up to 10 mm holds | No wall of this metal holds the coolant: a thicker one gets too hot. More film cooling or less pressure would help. | wall `auto`, then a chamber pressure of 25 bar |
| `out-of-range` | A held result needs a value outside its range | {result} can't be reached: {value} ends at {limit}. | thrust 4,000 kN at 16 bar; or a chamber of 0.8 m with a thrust of 230 kN |
| `results-do-not-agree` | Held results that still move after 60 steps of the search (3.6) | These results can't all hold: {list}. | none known. The reason exists so that the calculation always ends |

12 holes, 0.5 mm and 10 mm are first figures. With the supplied throat and nickel, `auto` still finds a wall at 23 bar and none at 24: the wall that would hold gets too hot to hold.

**The nearest value that closes.** Below the reasons stands the nearest value, of the number the player just changed, that gives an engine: "The nearest throat that works is 131.9 mm." That is for a throat of 80 mm with holes of 8 mm, and there the twelfth hole fits. One action takes it.

- It is found by halving the distance between the value typed and the last value of this number that closed: in this sitting, or in the parent block. The answer is a whole step, and one step closer to the typed value doesn't close.
- It is offered for the numbers of 3.3 and 4.3 only. A choice has no nearest value. For a result that was typed, the reason itself says where the range ends.
- If the last good value doesn't close either, because something else has changed since, the Bench offers nothing and keeps the reason.

A design past a limit is not one of these. It closes, it can be built, and it will teach something ([2.5](02-the-bench.md#25-four-answers)).

## 3.8 Controls

| Channel | Shown as | Type | Range | Step | Default | Always on the Console | What it does |
|---|---|---|---|---|---|---|---|
| `start` | Start | `command.guarded` | | | | yes | Runs the start sequence of PRP-M7 |
| `shutdown` | Stop | `command.guarded` | | | | yes | Closes the turbine valve, then the main valves |
| `throttle` | Throttle | `command.setting` | 0.40 to 1.07 of the rated chamber pressure | 0.01 | 1.00 | | The controller follows it at the rate of PRP-M7. Above 1.00 the engine wears faster, 1.7 times at 1.07 |
| `mixture_trim` | Mixture | `command.setting` | −0.10 to 0.10 of the mixture ratio | 0.01 | 0 | | More oxygen or more alcohol |
| `igniter_delay` | Igniter | `command.setting` | −0.50 to 0.50 s | 0.01 s | −0.20 s | | When the igniter lights, counted from the first propellant in the chamber. Negative is before it |

`critical` in the file is the column "Always on the Console". The rate of the throttle is that of PRP-M7.

**The delay** can be set until the start command, and then holds. The engine starts on 5% of its rated flow. The main valves open when the igniter's flame has burned through its link, which is part of the sequence of PRP-M7 and no setting. An igniter that lights late meets a chamber with unburned propellant in it. Some of it has already fallen out of the nozzle, with a time constant of 0.12 s, and the rest burns at once:

| Igniter lights behind the propellant by | 0.05 s | 0.07 s | 0.08 s | 0.10 s | 0.12 s |
|---|---|---|---|---|---|
| Highest pressure, times rated | 1.32 | 1.71 | 1.88 | 2.19 | 2.45 |

The sturdy chamber is rated to burst at 1.8, and nearly every one holds a little more. At 0.08 s the average chamber still holds. At 0.12 s none does.

A setting that costs nothing to misuse would be a trap without a lesson. The delay is on the Console because a real start is a sequence, and because the first hard start should be the player's own doing, with the times on record.

**The pump has to be cold first.** While the oxygen feed valve is open and the engine is off, oxygen bleeds through the pump and out of the engine: 0.15 kg/s until the metal is within 30 K of the boiling point, then 0.04 kg/s (PRP-M7). From 285 K that takes 66 s and 10 kg. In another engine the metal to cool, the bleed and the heat from the air all grow with the rated oxygen flow, so the time stays the same. `pump_temp` shows it. A start with a warmer pump isn't refused. It adds ten times as much to the exposure to a failed ignition.

**Without power the engine stops.** Springs shut the turbine valve and both main valves, with the times of `shutdown`. The engine stays off when the power comes back, until someone starts it again. A player who turns the power off during a run loses the readings and the firing, and not the engine.

**With power, nothing stops the engine by itself except a rule that someone wrote.** A crossed limit is a fact on the record and not a switch. The supplied Procedure watches one: it stops the engine when the chamber pressure passes 1.2 times its rated value (5.4). The player can add rules of their own. A dry tank puts out the flame and closes no valve, and then the turbine races ([5.6](05-a-firing.md#56-every-way-to-break-it-and-what-is-left-to-read)).

## 3.9 Readings

"Fitted" is what the supplied engine carries: 21 sensors. The player changes the count between the ends. A count is part of the block and touches no subsystem.

| Channel | Type | Shown as | Full scale | Fewest, most | Fitted |
|---|---|---|---|---|---|
| `chamber_pc` | `measure.pressure` | Chamber pressure | 1.25 × `chamber_pressure` | 1, 3 | 2 |
| `oxygen_flow` | `measure.flow` | Oxygen flow | 1.25 × figure | 0, 2 | 1 |
| `fuel_flow` | `measure.flow` | Alcohol flow | 1.25 × figure | 0, 2 | 1 |
| `pump_speed` | `measure.rotation` | Pump speed | 1.25 × figure | 0, 3 | 1 |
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
- **Only `chamber_pc` is always on the Console** (`critical`), which is why it has at least one sensor.
- **All need power.** An engine has no instrument that works without it.
- **How well a sensor measures** is PRP-M18 and document 10, and isn't in the file.
- **Bearing temperature is not offered,** because the simulation doesn't compute one. A bearing near its end shows in the vibration.
- **A sensor can be fitted later,** to a unit that exists, for the same 8 hours ([1.4](01-articles.md#14-from-a-draft-to-a-unit)).
- **Taking a sensor off costs nothing on the sheet and something in the Record.** The band of a figure nobody measures doesn't narrow, and a failure that only that sensor could see ends in "unknown beyond this point" ([5.6](05-a-firing.md#56-every-way-to-break-it-and-what-is-left-to-read)).

All channels work in `live` only, except the temperatures and `peroxide_level`, which also work in `coast` and `campaign`.

## 3.10 Work

Hours of one person's labor at quality level C, which is a factor of 1 (FLR-M6). First figures. [1.9](01-articles.md#19-work) says how hours become days, and [5.7](05-a-firing.md#57-what-a-firing-costs) gives the total of a firing.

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

The entries of `[work.build]` have the names of the subsystems, plus `assembly`, because a new block pays for new drawings and tools only where it changed ([1.9](01-articles.md#19-work)).

## 3.11 What is drawn

The drawing on the Bench, the engine on the stand and the physics use one contour, that of PRP-M4, so a dimension on the drawing is the number the simulation used. The origin is the throat's center, and the axis points to the exit. The geometry of each part belongs to `helio-shape`. The family file has at least these parts:

| Part of `[shape]` | Subsystem | What it is, with its size | Metal |
|---|---|---|---|
| `injector` | chamber | A plate as wide as the chamber, 0.10 × throat thick, with a dome a quarter as high as it is wide, and the thrust mount on top | `steel-304l` |
| `chamber_wall` | cooling | Profile `chamber`, the hot wall, `wall_thickness` thick | `wall_material` |
| `bell_wall` | cooling | Profile `bell`, the hot wall, `wall_thickness` thick, `length_percent` 100 × `bell_length` | `wall_material` |
| `outer_wall` | cooling | The same two profiles, 2 mm outside the hot wall and 2 mm thick, with the ring where the coolant enters | `steel-304l` |
| `exit_ring` | nozzle | A ring at the exit, a tube of 0.06 × throat | `steel-304l` |
| `turbopump` | pumps | A drum, throat × √(chamber pressure / 16 bar) wide and 1.5 × throat × √(1.57 bar / `pump_inlet_pressure`) long | `steel-304l` |
| `peroxide_tank` | pumps | A bottle, 1.25 × throat × √(chamber pressure / 16 bar) wide and 0.55 m × (chamber pressure / 16 bar) × (`peroxide_time` / 75 s) long | `al-2219` |
| `lines` | valves | Two pipes of 0.35 × throat × √(chamber pressure / 16 bar), from the pumps to the injector and the ring, with the main valves on them, and a box of 0.30 × 0.20 × 0.15 m for the controller | `steel-304l` |

- **These sizes are first figures and change no mass.** The dry mass is the calculated figure, and the shape only spreads it ([technical design 06](../../tech/06-content-and-assets.md), section 2). An artist may refine every part but `chamber_wall`, `bell_wall` and `exit_ring`, whose surfaces are the physics.
- **Sizes that no row names:** the walls of dome, rings, bottle, box and pipes are 2 mm. The mount is a plate half a throat wide and 20 mm thick. The ring where the coolant enters is a tube of 0.10 × throat, just above `exit_ring`. Drum and bottle stand upright on opposite sides of the chamber, 0.15 m from it, with their lower ends at the height of the throat. The box hangs between them, 1.3 × throat + 0.15 m from the axis. The way of the pipes is free.
- **`[detail]`** for welds and bolts: `fastener = "12 mm"`, and `pitch = 5`, the distance between two bolts in fastener diameters.
- **A part uses only parameters that touch its subsystem.** This table does.
- **The length of the chamber** is a calculated figure, which a shape can't name. Written out, with throat $D_t$, contraction ratio $c$ and characteristic length $L^{\ast}$, it is the cone plus the cylinder:

$$L_{cone}=\frac{\sqrt3}{2}D_t(\sqrt c-1),\qquad L_{chamber}=L_{cone}+\frac{L^{\ast}}{c}-L_{cone}\frac{c+\sqrt c+1}{3c}$$

For the supplied engine that is 0.389 m.

- **The passage is drawn at 2 mm** in the shape, whatever its true width, because `coolant_gap` is a calculated figure too. The round detail of [2.3](02-the-bench.md#23-the-drawing-answers) draws `wall_thickness`, `coolant_gap` and `outer_wall` as they are.
- **Three points to attach to:** `oxygen_inlet` and `fuel_inlet`, both of the kind `propellant-line`, side by side on the upper end of the drum, and `mount`, of the kind `thrust`, in the middle of the plate. An engine is held by its mount alone.

**Dimensions on the drawing.** Six can be dragged: throat, chamber and exit diameter, chamber length, bell length and wall thickness. Dragging the chamber's diameter changes `contraction_ratio`, and the others change what 3.6 and 3.3 say. Length overall and coolant passage are shown and can't be dragged, because they follow.

## 3.12 Twelve designs to test against

A second program has to reproduce these within the 2% of [BEN-01](06-checks-and-open-points.md). A is the supplied engine. The others change only what the first table says, and `auto` is the wall of 3.3.

| Design | Differs from the supplied engine in |
|---|---|
| A | nothing |
| B | `chamber_pressure` 20 bar, wall `auto` |
| C | `throat_diameter` 120 mm |
| D | `throat_diameter` 300 mm, `area_ratio` 6, wall `auto` |
| E | `chamber_pressure` 30 bar, `wall_material` `copper-chromium`, `coolant_speed` 24 m/s, wall `auto` |
| F | `chamber_pressure` 18 bar, `wall_material` `steel-304l`, wall `auto` |
| G | `orifice_diameter` 2.5 mm, `damping` `baffles` |
| H | `build` `light`, `inducers` `fitted` |
| I | `build` `conventional`, `mixture_ratio` 1.10, `contraction_ratio` 2, `characteristic_length` 0.8 m |
| J | `bell_length` 1.0, `film_cooling` 0, `injector_drop` 0.35, `damping` `cavities` |
| K | `chamber_pressure` 60 bar, `wall_material` `copper-chromium`, `coolant_speed` 30 m/s, `wall_thickness` 6 mm |
| L | `chamber_pressure` 8 bar, `throat_diameter` 500 mm, `area_ratio` 2.5 |

| Figure | A | B | C | D | E | F | G | H | I | J | K | L |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Thrust at sea level, kN | 93.8 | 122.1 | 23.4 | 140.8 | 193.4 | 107.9 | 93.8 | 93.8 | 93.1 | 95.3 | 410.1 | 176.0 |
| Thrust in vacuum, kN | 112.1 | 140.4 | 28.0 | 183.8 | 211.7 | 126.2 | 112.1 | 112.2 | 111.4 | 113.7 | 428.5 | 225.7 |
| Specific impulse at sea level, s | 209.6 | 217.9 | 209.1 | 201.5 | 228.3 | 214.2 | 210.7 | 209.5 | 204.5 | 217.1 | 236.8 | 181.5 |
| Specific impulse in vacuum, s | 250.6 | 250.7 | 250.0 | 263.0 | 250.0 | 250.6 | 251.9 | 250.4 | 244.8 | 258.8 | 247.4 | 232.8 |
| Oxygen, kg/s | 25.41 | 31.71 | 6.35 | 39.71 | 47.41 | 28.56 | 25.28 | 25.41 | 23.92 | 24.92 | 94.34 | 55.46 |
| Alcohol, kg/s | 19.55 | 24.39 | 4.89 | 30.54 | 36.47 | 21.97 | 19.45 | 19.55 | 21.75 | 19.17 | 72.57 | 42.67 |
| Peroxide, kg/s | 0.656 | 1.012 | 0.170 | 1.023 | 2.496 | 0.824 | 0.653 | 0.712 | 0.754 | 0.698 | 9.732 | 0.750 |
| All propellant, kg/s | 45.62 | 57.11 | 11.41 | 71.28 | 86.38 | 51.36 | 45.39 | 45.67 | 46.43 | 44.79 | 176.64 | 98.88 |
| Peroxide aboard, kg | 49.2 | 75.9 | 12.7 | 76.7 | 187.2 | 61.8 | 49.0 | 53.4 | 56.6 | 52.4 | 729.9 | 56.3 |
| Dry mass, kg | 234.1 | 259.2 | 71.7 | 432.2 | 360.7 | 245.0 | 241.2 | 111.0 | 210.8 | 252.6 | 522.8 | 600.8 |
| Length, m | 0.747 | 0.747 | 0.540 | 1.052 | 0.747 | 0.747 | 0.747 | 0.747 | 0.781 | 0.836 | 0.747 | 0.882 |
| Chamber length, m | 0.389 | 0.389 | 0.361 | 0.402 | 0.389 | 0.389 | 0.389 | 0.389 | 0.423 | 0.389 | 0.389 | 0.448 |
| Exit diameter, m | 0.480 | 0.480 | 0.240 | 0.735 | 0.480 | 0.480 | 0.480 | 0.480 | 0.480 | 0.480 | 0.480 | 0.791 |
| Chamber diameter, m | 0.416 | 0.416 | 0.208 | 0.520 | 0.416 | 0.416 | 0.416 | 0.416 | 0.339 | 0.416 | 0.416 | 0.866 |
| Hot wall above the throat, m² | 0.490 | 0.490 | 0.231 | 0.629 | 0.490 | 0.490 | 0.490 | 0.490 | 0.449 | 0.490 | 0.490 | 1.143 |
| Hot wall below the throat, m² | 0.438 | 0.438 | 0.109 | 1.163 | 0.438 | 0.438 | 0.438 | 0.438 | 0.438 | 0.530 | 0.438 | 0.940 |
| Coolant passage, mm | 1.98 | 2.46 | 0.97 | 2.47 | 2.29 | 2.22 | 1.97 | 1.98 | 2.20 | 1.94 | 3.57 | 2.09 |
| Wall, mm | 2.5 | 3.1 | 2.5 | 3.1 | 3.4 | 2.5 | 2.5 | 2.5 | 2.5 | 2.5 | 6.0 | 2.5 |
| Wall needed, mm | 2.36 | 3.05 | 1.32 | 3.05 | 3.33 | 2.46 | 2.36 | 2.75 | 2.82 | 2.68 | 10.46 | 2.99 |
| Coolant pushes on the wall with, bar | 16.9 | 19.3 | 18.3 | 16.8 | 34.0 | 18.1 | 16.9 | 19.6 | 20.1 | 18.8 | 59.6 | 11.9 |
| This wall holds, bar | 25.1 | 27.4 | 48.4 | 23.9 | 48.6 | 25.7 | 25.1 | 24.9 | 24.9 | 24.6 | 47.8 | 13.9 |
| Outer wall, mm | 1.00 | 1.00 | 1.00 | 1.06 | 1.67 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 3.06 | 1.12 |
| Throat wall, K | 836 | 975 | 880 | 888 | 680 | 1211 | 835 | 840 | 838 | 859 | 988 | 649 |
| Heat flux, MW/m² | 8.68 | 9.54 | 9.68 | 8.01 | 16.41 | 7.32 | 8.65 | 8.66 | 8.60 | 9.14 | 24.16 | 4.71 |
| Flux over burnout | 0.67 | 0.73 | 0.74 | 0.62 | 1.00 | 0.56 | 0.67 | 0.67 | 0.66 | 0.70 | 1.32 | 0.36 |
| Coolant out, K | 350 | 344 | 382 | 348 | 351 | 337 | 350 | 350 | 349 | 362 | 336 | 332 |
| Coolant boils at, K | 469 | 478 | 472 | 469 | 506 | 474 | 469 | 474 | 475 | 473 | 544 | 447 |
| Oxygen pump outlet, bar | 20.9 | 26.1 | 20.9 | 20.9 | 39.1 | 23.5 | 20.9 | 23.6 | 24.0 | 22.5 | 78.2 | 10.4 |
| Alcohol pump outlet, bar | 26.0 | 30.7 | 27.4 | 25.9 | 51.1 | 28.3 | 26.0 | 28.7 | 29.2 | 28.0 | 93.8 | 16.5 |
| Pump power, kW | 133.1 | 205.2 | 34.4 | 207.4 | 506.0 | 167.0 | 132.4 | 144.2 | 152.9 | 141.5 | 1972.7 | 152.1 |
| Pump speed, rpm | 9944 | 8902 | 19888 | 7955 | 7280 | 9380 | 9970 | 12430 | 9606 | 10042 | 5161 | 5822 |
| Oxygen inlet needs, bar | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.44 | 1.41 | 1.44 | 1.44 | 1.37 |
| Alcohol inlet needs, bar | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 1.19 | 0.57 | 1.22 | 1.19 | 1.19 | 0.99 |
| Chugs below, share of rated pressure | 0.83 | 0.78 | 0.83 | 0.83 | 0.70 | 0.81 | 0.83 | 0.83 | 0.93 | 0.64 | 0.58 | 0.98 |
| First tone, Hz | 1562 | 1566 | 3124 | 1250 | 1574 | 1564 | 1562 | 1562 | 1932 | 1562 | 1587 | 743 |
| Tone index | 0.313 | 0.349 | 0.157 | 0.391 | 0.425 | 0.332 | 0.313 | 0.313 | 0.253 | 0.247 | 0.597 | 0.465 |
| Separation margin | 3.20 | 3.98 | 3.20 | 1.99 | 5.94 | 3.59 | 3.20 | 3.20 | 2.98 | 3.20 | 11.77 | 2.80 |
| Injector holes | 101 | 113 | 25 | 158 | 138 | 107 | 402 | 101 | 103 | 84 | 194 | 312 |
| Work to build, h | 4893 | 5220 | 3250 | 6526 | 6489 | 4796 | 5710 | 8501 | 6009 | 5110 | 8925 | 7089 |

Two of them are past a limit, on purpose. E is past `burnout` (118% of its limit) and `tone` (106%). F is past `throat-wall` (114%). D comes within 3% of the limit for `tone`. H, I, J and L have a wall thinner than `auto` would give and still hold, because the line is judged without the factor of 1.4.

K and L aren't meant to be built. They stand far from the others, one at a high pressure and one wide at a low one, because a formula that is right near the supplied engine can go wrong far from it. K is past `throat-wall`, `burnout`, `tone` and `wall-strength` and gives more thrust than the first stand holds. L is past `tone`.
