# 04 The tank

Family `base.tank`, schema `family.tank/1`, file `packs/base/families/tank/tank.family.toml`. Status: `flown`. Open from the first minute, with two small tanks that have served six firings (5.9).

The physics is in [simulation document 03](../../simulation/03-structures-and-mass.md) for the shell (`STR-M` numbers) and in [document 02](../../simulation/02-propulsion.md) for gas, boil-off and the feed line (PRP-M8 and PRP-M17). All results come from [check_engine_and_tank.py](checks/check_engine_and_tank.py).

This is one of two kinds of part in the GDD's family "tank and structure". The other, a section of the hull with the frame for engines and the fins, is in [8.1](08-rocket-families.md#81-section-of-the-hull), because no stand needs it.

A tank here is a stand tank and a flight tank alike: a round barrel between two domes, with an outlet and a line to the pump. The stand doesn't care that a tank is heavier than it has to be. The first rocket does (4.12).

## 4.1 Four subsystems

| Id | Shown as | What is in it |
|---|---|---|
| `shell` | Shell | Barrel and domes |
| `gas` | Gas | Gas inlet, regulator, vent and relief valve |
| `insulation` | Insulation | The layer outside the shell |
| `outlet` | Outlet | Outlet and feed line down to the pump |

## 4.2 Choices

| Id | Shown as | What it is | Names at the Stand (default first) | Touches | What it trades |
|---|---|---|---|---|---|
| `contents` | Holds | The liquid inside | `lox`, `ethanol75` | all | Set by what the engine drinks |
| `material` | Metal | What barrel, domes and line are made of | `al-2219`, `steel-304l` | shell, outlet | Steel can be rolled thinner, down to 0.4 mm, and takes 0.8 times the work on the shell. It is still 41 kg heavier here, and the thin skin bursts at 9.4 bar instead of 13.6 |
| `construction` | Construction | How the skin is stiffened. Here it isn't | `plain` | shell | One name for now |
| `pressurization` | Pressurized by | Where the gas comes from that takes the liquid's place | `site-gas` | gas | One name for now. Nitrogen from the stand's own bottles |

`insulation`, shown as "Insulation", is the layer that keeps the heat out. It depends on what the tank holds:

| `contents` | Names | Trade |
|---|---|---|
| `lox` | `none`, `foam` | 25 mm of foam cut boil-off from 70 to 5 g/s, and cost 8 kg and 105 hours |
| `ethanol75` | `none` | Alcohol doesn't boil off |

It touches `insulation`.

## 4.3 Numbers

| Id | Shown as | Range | Step | Default | Touches |
|---|---|---|---|---|---|
| `diameter` | Diameter, inside | 0.30 to 10.00 m | 0.01 m | 1.10 m | all |
| `barrel_length` | Barrel length | 0 to 50.00 m | 0.01 m | 1.12 m | shell, insulation |
| `barrel_skin` | Barrel skin | `al-2219` 1.6 to 20.0 mm, `steel-304l` 0.4 to 20.0 mm | 0.1 mm | `auto` | shell |
| `dome_skin` | Dome skin | the same | 0.1 mm | `auto` | shell |
| `relief_pressure` | Relief valve opens at | 1.5 to 30.0 bar | 0.1 bar | 2.9 bar | shell, gas |
| `outlet_diameter` | Outlet diameter, inside | 20 to 600 mm | 1 mm | 100 mm | outlet |
| `line_length` | Line from tank to pump | 0.5 to 30.0 m | 0.1 m | 3.0 m | outlet |

Pressures here and everywhere on the Bench are absolute, unless the name says "above" or "below the outside air".

`barrel_skin` and `dome_skin` are the only numbers here that can be `auto`: the thinnest skin that STR-M2 allows for the relief pressure and the weight of the liquid, with the factors and the smallest gauge of STR-M2, rounded up to the step. On a stand nothing speeds up, so the liquid weighs what it weighs at rest (a load factor of 1 in STR-M2), and it is counted over the whole height from dome to dome, as if the tank were full to the top. The domes are ellipsoids 1/√2 radii deep, about 0.707. Their shape can't be changed at the Stand.

A tank is filled to 97% at most. The rest is gas space.

| Number | What it is | Turn it up | Turn it down |
|---|---|---|---|
| Diameter | The tank's width inside | More room in less height. The skin has to grow with it, and a wide tank gives the pump less height of liquid | A tall, slim tank, more surface for its room, longer line |
| Barrel length | The straight part between the two domes | More propellant, longer firings. More mass, more surface to boil off, crushed more easily | The engine runs dry sooner |
| Barrel and dome skin | The thickness of the metal | Heavier, bursts later, crushed later | Lighter. Under what `auto` gives, the factor on strength is used up |
| Relief pressure | The pressure at which a valve opens and lets gas out | More pressure for the pumps. Above about 9 bar the skin grows, and long before that each filling uses up more of the tank's life | Lighter in a large tank, longer life. Little room above the working pressure, so the valve opens in use |
| Outlet diameter | The width of the opening and the line at the bottom | Less pressure lost on the way to the pump. Heavier line, more liquid left over in it | Lighter. The pump inlet starves: at 70 mm, oxygen arrives at 1.8 bar instead of 2.5 |
| Line length | How far the liquid falls from the tank to the pump | More height, so a little more pressure at the pump. More mass and liquid left over | The tank stands closer to the flame |

**On a small tank most of these prices are hidden.** A skin of 1.6 mm is the thinnest that can be welded in this metal (STR-M2), and the supplied tanks need only 0.55 mm for their pressure. So the relief pressure costs no mass up to about 8.8 bar. The Bench says which of the two rules sets the skin: "set by the thinnest sheet, not by pressure". Without those words the player would learn something false about tanks.

## 4.4 What single changes do

The supplied oxygen tank with one value changed.

| Change | Holds, kg | Barrel and dome skin, mm | Dry mass, kg | Bursts at, bar | Crushed at, bar below outside | Rated cycles | Boil-off, g/s | Work, h |
|---|---|---|---|---|---|---|---|---|
| **Supplied** | 1,723 | 1.6, 1.6 | 66.9 | 13.6 | 0.112 | 6,590,000 | 69.6 | 949 |
| Barrel 1.62 m | 2,249 | 1.6, 1.6 | 81.0 | 13.6 | 0.077 | 5,340,000 | 86.8 | 1,053 |
| Diameter 1.50 m, barrel 0.18 m | 1,735 | 1.6, 1.6 | 63.9 | 10.3 | 0.438 | 733,000 | 65.9 | 927 |
| Relief at 5 bar | 1,723 | 1.6, 1.6 | 66.9 | 13.6 | 0.112 | 25,700 | 69.6 | 949 |
| Relief at 12 bar | 1,723 | 2.2, 1.6 | 78.8 | 18.4 | 0.248 | 822 | 69.6 | 949 |
| Barrel skin 3.0 mm | 1,723 | 3.0, 1.6 | 94.6 | 18.9 | 0.539 | over 10⁸ | 69.6 | 949 |
| `steel-304l` | 1,723 | 0.9, 0.7 | 108.1 | 9.4 | 0.071 | 1,280,000 | 69.6 | 826 |
| `foam` | 1,723 | 1.6, 1.6 | 74.7 | 13.6 | 0.112 | 6,590,000 | 5.2 | 1,054 |
| Outlet 70 mm | 1,723 | 1.6, 1.6 | 63.9 | 13.6 | 0.112 | 6,590,000 | 69.6 | 937 |
| Outlet 150 mm | 1,723 | 1.6, 1.6 | 71.9 | 13.6 | 0.112 | 6,590,000 | 69.6 | 969 |
| Line 6.0 m | 1,723 | 1.6, 1.6 | 76.9 | 13.6 | 0.112 | 6,590,000 | 69.6 | 949 |
| No barrel | 545 | 1.6, 1.6 | 35.3 | 13.6 | 1.013 | 10,800,000 | 30.9 | 717 |
| Diameter 1.50 m, barrel 0.18 m, `foam` | 1,735 | 1.6, 1.6 | 71.3 | 10.3 | 0.438 | 733,000 | 4.9 | 1,026 |

"Bursts at" is the weaker of barrel and domes, as an absolute pressure outside which stands one atmosphere. It is the rated strength at room temperature, which 99 of 100 sound tanks exceed. The average one holds 1.09 times as much, 14.8 bar for the supplied tank. Liquid oxygen makes this metal about a quarter stronger still (STR-M1). The sheet doesn't count on that, because a tank is also filled with gas while it is warm.

## 4.5 Calculated figures

| Figure | Unit | Shown as | Model | Oxygen | Alcohol |
|---|---|---|---|---|---|
| `volume` | m³ | Volume, inside | STR-M2 | 1.557 | 1.605 |
| `capacity` | kg | Holds, at 97% | volume × density | 1,723 | 1,332 |
| `surface_area` | m² | Surface | STR-M2 | 6.96 | 7.13 |
| `length` | m | Dome to dome, inside | barrel + 1.414 radii | 1.90 | 1.95 |
| `dry_mass` | kg | Dry mass, without sensors | STR-M2, M3 | 67 | 68 |
| `skin_needed` | mm | Barrel skin that the pressure needs | STR-M2 | 0.55 | 0.51 |
| `burst_pressure` | bar | Bursts at, the weaker of barrel and domes | STR-M6 | 13.6 | 13.6 |
| `crush_pressure` | bar | Crushed at, below the outside pressure. At most 1.013, because the outside air can't push harder. A tank without a barrel has this value | STR-M6 | 0.112 | 0.107 |
| `rated_cycles` | | Fillings to relief pressure in its rated life | STR-M13: a quarter of its $N_f$ with $K_f$ = 2, for the barrel, loaded from zero to the relief pressure plus the weight of a full tank, less one atmosphere | 6,590,000 | 18,100,000 |
| `boil_off` | g/s | Boil-off, full and vented | PRP-M22 bare, 10 g/s for each m². With foam, its conductivity (document 06): 0.74 g/s for each m² | 70 | 0 |
| `sensor_count` | | Sensors fitted | 4.8 | 4 | 4 |

All but `rated_cycles` may stand in `[work]` and `full_scale`. `barrel_skin` and `dome_skin` have their sized values there too.

In a vehicle a tank has two more figures, because an engine drinks from it: `burn_time`, the seconds a full tank lasts at full thrust (65.8 s for oxygen, 66.2 s for alcohol), and `inlet_pressure`, the lowest pressure at the pump during the plan (2.60 bar for oxygen and 2.35 bar for alcohol with the plan of 5.4). Without an engine they are absent, never zero, so a family file can't name them. `burn_time` may stand in the `[solve]` table of the vehicle, `inlet_pressure` may not, because it depends on the plan. One figure comes from the plan: `loaded_mass`, in kg (1,560 and 1,200).

**Every unit is weighed** at the end of its build, engine and tank alike, inside the hours of `assembly`. From then on its `dry-mass` has no band. Before that, a tank's mass shows two values, basic and predicted. The predicted one has the allowance for growth of STR-M3: 15% while the draft changes and 10% from the Commit to build. The step of 5% in STR-M3 is for parts that are tested before they are weighed, and none here is. An engine has no such allowance. Its band before weighing is the unit spread of mass, ±3.0 kg for the supplied design.

## 4.6 Results the player can type, and when no tank closes

| Type this | Solves | Written in a draft as |
|---|---|---|
| Capacity | `barrel_length` | `barrel_length = "capacity = 2000 kg"` gives 1.38 m |

How long the engine can run is a result of tank and engine together, so it stands with the two of them (5.2).

| Reason | When | What the Bench says |
|---|---|---|
| `no-skin-holds` | A skin is `auto`, and needs more than 20 mm | At this diameter and pressure the skin would be {skin} mm thick. The mill rolls 20 mm at most. |
| `out-of-range` | A held result needs a value outside its range | As for the engine (3.7) |
| `outlet-too-wide` | The outlet is wider than half the tank | An outlet of {outlet} mm doesn't fit into a dome of {diameter} m. |

The examples that tests use are a diameter of 10 m with a relief pressure of 30 bar, a capacity of 200,000 kg, and an outlet of 600 mm in a tank of 1.10 m. Below the reasons stands the nearest value that closes, by the rule of 3.7.

## 4.7 Controls

| Channel | Shown as | Type | Range | Step | Default | Always on the Console | What it does |
|---|---|---|---|---|---|---|---|
| `gas_setting` | Tank pressure | `command.setting` | 1.05 bar to the relief pressure | 0.05 bar | relief pressure less 0.5 bar, and at least 1.05 bar | yes | The regulator holds this pressure in the gas space |
| `gas_supply` | Gas supply | `command.switch` | `off`, `on` | | `off` | yes | Lets gas in |
| `vent` | Vent | `command.switch` | `shut`, `open` | | `open` | yes | Lets gas and vapor out |
| `feed_valve` | Feed valve | `command.switch` | `shut`, `open` | | `shut` | yes | Lets liquid down to the pump |

In the file the default is `"= max(1.05 bar, relief_pressure - 0.5 bar)"`: 2.4 bar for the oxygen tank and 2.2 bar for the alcohol tank. A switch names its states in the order above. A regulator can be set up to the point where the relief valve opens. The tank then breathes gas out through the valve, which costs nitrogen and shows.

Filling and draining belong to the stand, not to the tank (5.3). Without power the vent, the gas supply and the feed valve stay where they are, and the regulator goes on holding its pressure.

## 4.8 Readings

| Channel | Type | Shown as | Full scale | Fewest, most | Fitted | Power |
|---|---|---|---|---|---|---|
| `gas_pressure` | `measure.pressure` | Gas pressure | 1.5 × `relief_pressure` | 1, 3 | 1 | yes |
| `level` | `measure.level` | Level, share of full | 1 | 1, 2 | 1 | yes |
| `liquid_temp` | `measure.temperature` | Liquid temperature | 400 K | 0, 2 | 1 | yes |
| `vent_position` | `measure.position` | Vent, share open | 1 | 0, 1 | 1 | yes |
| `shell_strain` | `measure.strain` | Strain of the barrel, shown in millionths | 0.005 | 0, 4 | 0 | yes |
| `gas_gauge` | `measure.pressure` | Gauge on the tank | 1.5 × `relief_pressure` | 0, 1 | 1 | **no** |

`gas_pressure` and `level` are always on the Console (`critical`). All channels of a tank, controls included, work in `live`, `coast` and `campaign`, because a loaded tank stands and boils for hours. The strain gauge is the one that a stand usually leaves off, and the only one that shows a skin working near its limit before it goes.

`gas_gauge` doesn't count as a sensor in `sensor_count`: it needs no wire and no calibration run. What an instrument without power can and can't do is in [1.8](01-articles.md#18-controls-readings-and-power).

## 4.9 Work

First figures, as in 3.10.

```toml
[constants]
metal_work = { by = "material", al-2219 = 1.0, steel-304l = 0.8 }
foam_work  = { by = "insulation", none = 0, foam = 1 }
foam_thickness = { by = "insulation", none = "0 mm", foam = "25 mm" }   # for the shape

[work.build]
shell      = "= (200 h + 60 h * surface_area / 1 m^2) * metal_work"
gas        = "= 120 h"
insulation = "= 15 h * foam_work * surface_area / 1 m^2"
outlet     = "= 80 h + 40 h * outlet_diameter / 100 mm"
assembly   = "= 60 h + 8 h * sensor_count"

[work.mount]
mount      = "= 80 h"

[work.firing]
check_out  = "= 4 h * sensor_count"
load       = "= 0.01 h * loaded_mass / 1 kg"

[work.turnaround]
make_safe  = "= 0.01 h * loaded_mass / 1 kg"
read_data  = "= 2 h * sensor_count"
inspect    = "= 5 h * surface_area / 1 m^2"
```

The supplied oxygen tank takes 949 h, the alcohol tank 960 h.

## 4.10 What is drawn

| Part of `[shape]` | Subsystem | What it is, with its size | Metal |
|---|---|---|---|
| `barrel` | shell | A cylinder, `diameter` wide inside, `barrel_length` long, `barrel_skin` thick | `material` |
| `domes` | shell | Profile `dome`, twice: `diameter` wide inside, with `aspect = "= 1 / sqrt(2)"`, which is depth over radius, `dome_skin` thick | `material` |
| `foam` | insulation | A layer `foam_thickness` thick on the outside of `barrel` and `domes`. It finds that surface by a joint, so it needs no skin parameter. A layer of 0 mm isn't drawn | `foam` |
| `gas_fittings` | gas | On the top dome: a gas inlet of 25 mm, a vent of 80 mm, a relief valve of 60 mm and a gauge of 100 mm | `steel-304l` |
| `line` | outlet | A pipe `outlet_diameter` wide inside, `line_length` long, 2 mm thick, with the feed valve at its top | `material` |

As for the engine, the sizes of small parts are first figures and change no mass. Gas inlet, vent and relief valve are pipes 150 mm long with walls of 2 mm, and the gauge is 40 mm deep. `[detail]` has `fastener = "12 mm"`, `pitch = 5` and `plate_width = "1.2 m"`, the height of one ring of the barrel. The origin is the center of the lower dome's rim, and the axis points up.

**Points to attach to:** `outlet`, the lower end of the line, of the kind `propellant-line`, and `saddle`, at the origin, of the kind `tank`, which carries the tank and its gas, filling, vent and wires.

**The line** is drawn straight down for `line_length`. Where it is joined to an engine, a level pipe of the same width runs from its lower end to the inlet. That pipe has no mass and loses no pressure (5.1).

Diameter, barrel length, outlet diameter and line length can be dragged.

## 4.11 The two supplied tanks

They are block 1 and block 2 of the family.

| | Oxygen tank, block 1 | Alcohol tank, block 2 |
|---|---|---|
| `contents` | `lox` | `ethanol75` |
| `barrel_length` | 1.12 m | 1.17 m |
| `relief_pressure` | 2.9 bar | 2.7 bar |
| Everything else | the defaults | the defaults |
| `barrel_skin`, `dome_skin` as settled | 1.6 mm, 1.6 mm | 1.6 mm, 1.6 mm |

## 4.12 What a tank needs to fly

None of this is in the file at the Stand. It comes with the first rocket.

- **One more name for `pressurization`: `bottled-helium`.** A tank on a stand takes nitrogen from the ground. A tank that flies brings a bottle of helium at 300 bar, on the subsystem `gas`. Gas and bottle weigh `13.5 m_g`, with `m_g = 1.49 p V / (R · 293 K)`, `p` half a bar below `relief_pressure`, `V` the tank's volume and `R` 2,077 J/(kg K) (PRP-M17, and R for the bottle). For the supplied oxygen tank that is 0.9 kg and 11 kg. It adds 40 hours to the entry `gas` (F). The controls stay the same: `gas_supply` opens the bottle in place of the pad's line.
- **Two more points to attach to,** `lower_ring` and `upper_ring`, of the kind `ring`, at the rims of the two domes ([7.3](07-vehicles.md#73-how-parts-are-joined)).
- **The barrel also carries what stands on it.** `barrel_skin` `auto` is then the thinnest that holds the pressure and the vehicle's `line_load` ([7.4](07-vehicles.md#74-what-a-part-is-given-by-its-vehicle)). It gains a figure `load_held`, the formula of [7.4](07-vehicles.md#74-what-a-part-is-given-by-its-vehicle) for a tank with gas in it, and the line `line-load` that compares the two.
- **Its line `boil-off`** goes on counting after liftoff, and nothing tops the tank up any more.
