# 04 The tank

Family `base.tank`, schema `family.tank/1`, file `packs/base/families/tank/tank.family.toml`. Open from the first minute, with Heritage on two small tanks.

The physics is in [simulation document 03](../../simulation/03-structures-and-mass.md) for the shell (`STR-M` numbers) and in [document 02](../../simulation/02-propulsion.md) for gas, boil-off and the feed line (PRP-M8 and PRP-M17). All results come from [check_engine_and_tank.py](checks/check_engine_and_tank.py).

A tank here is a stand tank and a flight tank alike: a round barrel between two domes, with an outlet and a line to the pump. The stand doesn't care that a tank is heavier than it has to be. The first rocket will.

## 4.1 Four subsystems

| Id | Shown as | What is in it |
|---|---|---|
| `shell` | Shell | Barrel and domes |
| `gas` | Gas | Gas inlet, regulator, vent and relief valve |
| `insulation` | Insulation | The layer outside the shell |
| `outlet` | Outlet | Outlet and feed line down to the pump |

## 4.2 Choices

| Id | Shown as | Names at the Stand (default first) | Touches | What it trades |
|---|---|---|---|---|
| `contents` | Holds | `lox`, `ethanol75` | all | Set by what the engine drinks |
| `material` | Metal | `al-2219`, `steel-304l` | shell, outlet | Steel can be rolled thinner, down to 0.4 mm, and takes 0.8 times the work on the shell. It is still 40 kg heavier here, and the thin skin bursts at 9.4 bar instead of 13.6 |
| `construction` | Construction | `plain` | shell | One name for now |
| `pressurization` | Pressurized by | `site-gas` | gas | One name for now. Nitrogen from the stand's own bottles |

`insulation` depends on what the tank holds:

| `contents` | Names | Trade |
|---|---|---|
| `lox` | `none`, `foam` | 25 mm of foam cut boil-off from 70 to 6 g/s, and cost 8 kg and 104 hours |
| `ethanol75` | `none` | Alcohol doesn't boil off |

It touches `insulation`.

## 4.3 Numbers

| Id | Shown as | Range | Step | Default | Touches |
|---|---|---|---|---|---|
| `diameter` | Diameter | 0.30 to 10.00 m | 0.01 m | 1.10 m | all |
| `barrel_length` | Barrel length | 0 to 50.00 m | 0.01 m | 1.12 m | shell, insulation |
| `barrel_skin` | Barrel skin | `al-2219` 1.6 to 20.0 mm, `steel-304l` 0.4 to 20.0 mm | 0.1 mm | `auto` | shell |
| `dome_skin` | Dome skin | the same | 0.1 mm | `auto` | shell |
| `relief_pressure` | Relief valve opens at | 1.5 to 30.0 bar | 0.1 bar | 2.9 bar | shell, gas |
| `outlet_diameter` | Outlet diameter | 20 to 600 mm | 1 mm | 100 mm | outlet |
| `line_length` | Line from tank to pump | 0.5 to 30.0 m | 0.1 m | 3.0 m | outlet |

Pressures here and everywhere on the Bench are absolute.

`auto` is the thinnest skin that STR-M2 allows for the relief pressure and the weight of the liquid, with the factors and the smallest gauge of STR-M2, rounded up to the step. The domes are ellipsoids 0.707 radii deep. Their shape can't be changed at the Stand.

A tank is filled to 97% at most. The rest is gas space.

| Number | Turn it up | Turn it down |
|---|---|---|
| Diameter | More room in less height. The skin has to grow with it, and a wide tank gives the pump less height of liquid | A tall, slim tank, more surface for its room, longer line |
| Barrel length | More propellant, longer firings. More mass, more surface to boil off, crushed more easily | The engine runs dry sooner |
| Barrel and dome skin | Heavier, bursts later, crushed later | Lighter. Under what `auto` gives, the margin on strength is gone |
| Relief pressure | More pressure for the pumps. Above about 8 bar the skin grows, and long before that each filling uses up more of the tank's life | Lighter in a large tank, longer life. Little room above the working pressure, so the valve opens in use |
| Outlet diameter | Less pressure lost on the way to the pump. Heavier line, more liquid left over in it | Lighter. The pump inlet starves: at 70 mm, oxygen arrives at 1.8 bar instead of 2.5 |
| Line length | More height, so a little more pressure at the pump. More mass and liquid left over | The tank stands closer to the flame |

**On a small tank most of these prices are hidden.** A skin of 1.6 mm is the thinnest that can be welded in this metal (STR-M2), and the supplied tanks need only 0.55 mm for their pressure. So the relief pressure costs no mass up to 8 bar. The Bench says which of the two rules sets the skin: "set by the thinnest sheet, not by pressure". Without those words the player would learn something false about tanks.

## 4.4 What single changes do

The supplied oxygen tank with one value changed.

| Change | Holds, kg | Barrel and dome skin, mm | Dry mass, kg | Bursts at, bar | Crushed at, kPa below outside | Rated cycles | Boil-off, g/s | Work, h |
|---|---|---|---|---|---|---|---|---|
| **Supplied** | 1,723 | 1.6, 1.6 | 67 | 13.6 | 11.2 | 6,600,000 | 70 | 949 |
| Barrel 1.62 m | 2,249 | 1.6, 1.6 | 81 | 13.6 | 7.7 | 5,300,000 | 87 | 1,053 |
| Diameter 1.50 m, barrel 0.18 m | 1,739 | 1.6, 1.6 | 64 | 10.3 | 43 | 730,000 | 66 | 928 |
| Relief at 5 bar | 1,723 | 1.6, 1.6 | 67 | 13.6 | 11.2 | 26,000 | 70 | 949 |
| Relief at 12 bar | 1,723 | 2.2, 1.6 | 79 | 18.4 | 24.8 | 820 | 70 | 949 |
| Barrel skin 3.0 mm | 1,723 | 3.0, 1.6 | 95 | 24.7 | 53.9 | over 10⁸ | 70 | 949 |
| `steel-304l` | 1,723 | 0.9, 0.7 | 108 | 9.4 | 7.1 | 1,300,000 | 70 | 826 |
| `foam` | 1,723 | 1.6, 1.6 | 75 | 13.6 | 11.2 | 6,600,000 | 6 | 1,054 |
| Outlet 70 mm | 1,723 | 1.6, 1.6 | 64 | 13.6 | 11.2 | 6,600,000 | 70 | 937 |
| Outlet 150 mm | 1,723 | 1.6, 1.6 | 72 | 13.6 | 11.2 | 6,600,000 | 70 | 969 |

"Bursts at" is the barrel alone, before the strength of the unit.

## 4.5 Calculated figures

| Figure | Unit | Shown as | Model | Oxygen | Alcohol |
|---|---|---|---|---|---|
| `volume` | m³ | Volume | STR-M2 | 1.557 | 1.605 |
| `capacity` | kg | Holds, at 97% | volume × density | 1,723 | 1,332 |
| `surface_area` | m² | Surface | STR-M2 | 6.96 | 7.13 |
| `length` | m | Dome to dome | barrel + 1.414 radii | 1.90 | 1.95 |
| `dry_mass` | kg | Dry mass, without sensors | STR-M2, M3 | 67 | 68 |
| `skin_needed` | mm | Barrel skin that the pressure needs | STR-M2 | 0.55 | 0.51 |
| `burst_pressure` | bar | Barrel bursts at | STR-M2 | 13.6 | 13.6 |
| `crush_pressure` | kPa | Crushed at, below the outside pressure | STR-M2 | 11.2 | 10.7 |
| `rated_cycles` | | Fillings to relief pressure in its rated life | STR-M13 | 6,600,000 | 18,000,000 |
| `boil_off` | g/s | Boil-off, full and vented | PRP-M17 | 70 | 0 |
| `sensor_count` | | Sensors fitted | 4.8 | 4 | 4 |

All but `rated_cycles` may stand in `[work]` and `full_scale`. `barrel_skin` and `dome_skin` have their sized values there too.

In a vehicle a tank has two more figures, because an engine drinks from it: `burn_time`, the seconds a full tank lasts at full thrust (65.8 s for oxygen, 66.2 s for alcohol), and `inlet_pressure`, the lowest pressure at the pump during the plan. One figure comes from the plan: `loaded_mass`, in kg.

**Mass before the first unit is weighed** shows two values, basic and predicted. The predicted one has the allowance for growth of STR-M3: 15% while the draft changes, 10% from the Commit to build, 5% after the first firing, and none after the first unit is weighed. The supplied tanks have been weighed. Engines have no such allowance.

## 4.6 Results the player can type, and when no tank closes

| Type this | Solves | Written in a draft as |
|---|---|---|
| Capacity | `barrel_length` | `barrel_length = "capacity = 2000 kg"` gives 1.38 m |

How long the engine can run is a result of tank and engine together, so it stands with the two of them (BEN 5.2).

| Reason | When | What the Bench says |
|---|---|---|
| `no-skin-holds` | A skin is `auto`, and needs more than 20 mm | At this diameter and pressure the skin would be {skin} mm thick. The mill rolls 20 mm at most. |
| `out-of-range` | A held result needs a value outside its range | As for the engine (BEN 3.7) |
| `outlet-too-wide` | The outlet is wider than half the tank | An outlet of {outlet} mm doesn't fit into a dome of {diameter} m. |

## 4.7 Controls

| Channel | Type | Range | Step | Default | Always on the Console | What it does |
|---|---|---|---|---|---|---|
| `gas_setting` | `command.setting` | 1.05 bar to the relief pressure | 0.05 bar | relief pressure less 0.5 bar | yes | The regulator holds this pressure in the gas space |
| `gas_supply` | `command.switch` | off, on | | off | yes | Lets gas in |
| `vent` | `command.switch` | shut, open | | open | yes | Lets gas and vapor out |
| `feed_valve` | `command.switch` | shut, open | | shut | yes | Lets liquid down to the pump |

The default is 2.4 bar for the oxygen tank and 2.2 bar for the alcohol tank. A regulator can be set up to the point where the relief valve opens. The tank then breathes gas out through the valve, which costs nitrogen and shows.

Filling and draining belong to the stand, not to the tank (BEN 5.3).

## 4.8 Readings

| Channel | Type | Shown as | Full scale | Fewest, most | Fitted | Power |
|---|---|---|---|---|---|---|
| `gas_pressure` | `measure.pressure` | Gas pressure | 1.5 × `relief_pressure` | 1, 3 | 1 | yes |
| `level` | `measure.level` | Level, share of full | 1 | 1, 2 | 1 | yes |
| `liquid_temp` | `measure.temperature` | Liquid temperature | 400 K | 0, 2 | 1 | yes |
| `vent_position` | `measure.position` | Vent, share open | 1 | 0, 1 | 1 | yes |
| `shell_strain` | `measure.strain` | Strain of the barrel, millionths | 5000 | 0, 4 | 0 | yes |
| `gas_gauge` | `measure.pressure` | Gauge on the tank | 1.5 × `relief_pressure` | 0, 1 | 1 | **no** |

`gas_pressure` and `level` are always on the Console. The strain gauge is the one that a stand usually leaves off, and the only one that shows a skin working near its limit before it goes.

`gas_gauge` doesn't count as a sensor in `sensor_count`: it needs no wire and no calibration run. What an instrument without power can and can't do is in BEN 1.8.

## 4.9 Work

First figures, as in 3.10.

```toml
[constants]
metal_work = { by = "material", al-2219 = 1.0, steel-304l = 0.8 }
foam_work  = { by = "insulation", none = 0, foam = 1 }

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

| Part of `[shape]` | Subsystem | Follows |
|---|---|---|
| `barrel` | shell | `diameter`, `barrel_length`, `barrel_skin` |
| `domes` | shell | `diameter`, `dome_skin`. Ellipsoids 0.707 radii deep |
| `foam` | insulation | `diameter`, `barrel_length`. 25 mm, when fitted |
| `gas_fittings` | gas | `diameter`. Inlet, vent, relief valve, the gauge |
| `line` | outlet | `outlet_diameter`, `line_length`, `diameter` |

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
