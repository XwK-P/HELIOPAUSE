# 09 Spacecraft families

What stays up there or comes back: power, radio, bus, capsule and instruments. Rules that hold for all of them are in [7.2](07-vehicles.md#72-what-documents-08-and-09-leave-out-because-it-is-always-the-same). All numbers come from [check_families.py](checks/check_families.py).

## 9.1 Power unit

`base.power`, schema `family.power/1`, file `packs/base/families/power/power.family.toml`. Cells that live on sunlight, batteries for the shade, generators that live on warm metal, and the box that keeps the voltage. Physics: THP-M11 to M13 and M15.

**Subsystems:** `array`, `battery`, `generators`, `control`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `cells` | Solar cells | `none`, `silicon-1958` | `silicon-1958` | array | The only cell of the time. It weakens fast in the radiation belts |
| `mounting` | Cells stand | `body`, `paddles` | `body` | array | On the skin some cells see the Sun whatever the attitude. Paddles face it whole, if the vehicle holds still, and weigh nearly twice as much |
| `cell_area` | Area of cells | `silicon-1958` 0.05 to 50.00 m², `none` 0 to 0, 0.05 m² | 1.50 m² | array | More power, more mass and work |
| `cover_glass` | Glass over the cells | `thin`, `thick` | `thin` | array | 100 or 500 µm. Thick glass keeps out more of the belts and weighs 0.9 kg more for a square meter |
| `battery` | Battery | `none`, `nickel-cadmium`, `silver-zinc` | `nickel-cadmium` | battery | Nickel and cadmium can be charged again, some thousands of times. Silver and zinc hold five times as much, once |
| `battery_energy` | Holds | 0 to 0 with `none`, else 10 to 20,000 Wh, 10 Wh | 100 Wh | battery | Longer in the shade, and shallower swings that wear it less. Mass |
| `generator` | Generator | `none`, and with the technology `radioisotope-generator` also `lead-telluride`, `silicon-germanium` | `none` | generators | Warmth of plutonium turned to electricity, for decades and in the dark. Heavy, slow to build, and hot |
| `generators` | How many | 0 to 0 with `none`, else 1 to 12, 1 | 1 | generators | More power, more mass |
| `rated_power` | Control box, up to | 10 to 2,000 W, 10 W | 60 W | control | What flows through it at most. More mass |
| `spares` | Spare | `none`, `cold` | `cold` | control | A second box, switched off until it is needed. A box that is off ages at a tenth of the pace (FLR-M2). Mass and work twice |

`cover_glass` is a fixed line without cells.

| Change | New in sunlight, W | New from generators, W | After 42 years, W | Battery, kg | Mass, kg | Work, h |
|---|---|---|---|---|---|---|
| **Default**: an early satellite that spins | 57 | 0 | none | 4.0 | 19.3 | 600 |
| Cells on `paddles`, vehicle on three axes | 178 | 0 | none | 4.0 | 23.0 | 660 |
| `thick` cover glass | 57 | 0 | none | 4.0 | 20.6 | 600 |
| 3.0 m² of cells | 114 | 0 | none | 4.0 | 23.8 | 720 |
| Battery 300 Wh | 57 | 0 | none | 12.0 | 27.3 | 620 |
| `silver-zinc`, 300 Wh | 57 | 0 | none | 2.3 | 17.6 | 620 |
| No spare control box | 57 | 0 | none | 4.0 | 13.9 | 390 |
| Four `lead-telluride`, no cells, no battery, 160 W | 0 | 160 | 48 | 0.0 | 88.2 | 1,760 |
| One `silicon-germanium`, no cells, no battery, 160 W | 0 | 157 | 81 | 0.0 | 66.8 | 1,010 |
| Two `silicon-germanium`, 320 W | 0 | 314 | 161 | 0.0 | 123.4 | 1,740 |

| Figure | Formula |
|---|---|
| `array_power` | 119 W/m² of 1958's cells, new and facing the Sun at Earth's distance, at 310 K (THP-M12), times `cell_area` and the share that faces the Sun: on the body 0.318 when it spins and 0.25 on three axes, on paddles 0.25 when it spins and 1 on three axes. Farther out, and with wear, by THP-M12 |
| `generator_power` | THP-M15, times `generators`: 157 W new, 81 W after 42 years for `silicon-germanium`, 40 and 12 W for `lead-telluride` |
| `heat` | 2,400 and 650 W for each generator. They sit on a truss outside |
| `dry_mass` | Cells 3.0 kg/m² on the body, 5.5 on paddles, 0.9 more for `thick`. Battery 25 Wh/kg, or 130 for `silver-zinc` (THP-M13). Generators 37.7 or 13.6 kg each (THP-M15), and a truss of 4.75 kg for each pair or less. Control `0.18 rated_power^0.83`, twice with a spare (R) |
| `cycles_rated` | `500 · D^(−2.54)` for nickel and cadmium, `D` the share taken out each time (THP-M13) |

**The sum.** Each second THP-M11 adds what is made, takes off what is drawn, and lets the battery carry the difference. When that isn't enough it switches loads off by the seven priorities of THP-M11, the highest number first:

| Part | Its loads, each with its power and its priority |
|---|---|
| Guidance unit (8.2) | `program` and gyros of all copies, 0. `steering`, 143 W for each copy and what moves vanes or gimbal, 1. `receiver`, 14.7 W for each copy, 1. `sender`, `4 radio_power` for each copy, 2 |
| Jets | `valves`, `valve_power` while they are open, 1 |
| Radio | `receiver`, 8.7 W and 2 with a transponder, 1. `sender`, `4 transmit_power`, 2 |
| Bus | `logic`, 4 W, 0. `axes`, 21 W with `three-axis`, 1. `heaters`, 1. `recorder`, 4 W, 5 |
| Capsule | `switching`, its own wires and gauges, 40 W, 0. `fans`, 63 W for each person, 0. `cabin`, pumps and regulators, 30 W with a crew, 3. `lights`, 20 W with a crew, 6 |
| Instrument | `instrument`, 5 |

Together the loads of a part are its figure `power`. A family file lists them in a table `[loads]`, each with `power`, an expression, and `priority`. The player may change a priority, in a Procedure or by hand.

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `control_box`, with `cold` | Control box | `command.switch` | `first`, `second` | `first` | no | Which one works |
| `made` | Power made | `measure.power` | to `rated_power` | 1, 1 to 2 | yes | Of cells and generators |
| `used` | Power used | `measure.power` | to `rated_power` | 1, 1 to 2 | yes | |
| `battery_level`, with a battery | Charge | `measure.level` | to 1 | 1, 1 to 2 | yes | |
| `bus_voltage` | Voltage | `measure.voltage` | to 40 V | 1, 0 to 2 | no | 28 V when all is well |

"Change to the second box", "it changed to the second box".

| Line | Group | Value | Limit |
|---|---|---|---|
| `power-in-light` | power | What is drawn, on average over a turn around its world, over what is made | 100% |
| `battery-depth` | power | Deepest swing of the battery in the plan | 100% |
| `battery-life` | loads and wear | Swings of the plan over `cycles_rated`, with those it has had | 100% |
| `cells-left` | loads and wear | Share of the new power that the cells still give at the end of the plan, after the dose of their orbit (THP-M12) | None. The words say what is left, and `power-later` judges it |
| `control-load` | power | Greatest power through the box | `rated_power` |

```toml
[work.build]
array      = "= 80 h * cell_area / 1 m^2 * mounting_work"                      # body 1.0, paddles 1.5
battery    = "= has_battery * (10 h + 0.1 h * battery_energy / 1 Wh)"
generators = "= 250 h * generators"
control    = "= (120 h + 1.5 h * rated_power / 1 W) * boxes"
assembly   = "= 40 h + 8 h * sensor_count"
```

**Drawn:** cells as a dark skin in squares of 20 mm, paddles on arms, generators as finned cylinders on a truss of 2.5 m. **Points:** `base` (`inside`), `cells` (`skin`), `truss` (`skin`).

## 9.2 Radio

`base.communications`, schema `family.communications/1`, file `packs/base/families/communications/radio.family.toml`. A sender, a receiver and an antenna for more than the range can see. Physics: GNC-M15 and M16.

**Subsystems:** `sender`, `receiver`, `antenna`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `band` | Band | `108-mhz`, `960-mhz`, `2300-mhz` | `108-mhz` | all | A low band needs no pointing. A high one makes a narrow beam from the same dish, and needs a tube to send |
| `transmit_power` | Sends with | 0.1 to 100.0 W, 0.1 W | 0.1 W | sender | Four times as much carries twice as far. The sender draws four times what it sends |
| `dish_diameter` | Dish, across | 0 to 5.00 m, 0.01 m | 0 | antenna | Twice as wide carries twice as far, in a beam half as wide. 0 is a whip that sends all around |
| `carrier_share` | Left in the carrier | 0.05 to 0.90, 0.01 | 0.10 | sender | The station holds on to the carrier, and reads the rest. More of it keeps contact farther, and leaves less for data |
| `slowest_rate` | Slowest step | 1 to 1,000 bit/s, 1 bit/s | 16 bit/s | sender | Half the pace carries 1.4 times as far. There are eight steps, each twice the one before |
| `coding` | Coding | `none`, `convolutional` | `none` | sender | Coded data can be read at a quarter of the strength |
| `transponder` | Answers for ranging | `none`, `fitted` | `none` | receiver | Sends back what it hears, so the ground can measure distance and speed (GNC-M15). 2 kg and 2 W |
| `spares` | Spare | `none`, `cold` | `none` | sender, receiver | A second set, switched off |

| Change | Gain, dBi | Beam, ° | Reaches into 26 m of 1964, au | Into 70 m of 1995, au | Power, W | Mass, kg | Work, h |
|---|---|---|---|---|---|---|---|
| **Default**: a beacon of 1957 | 0.0 | 360.0 | none | none | 9.1 | 10.1 | 296 |
| Radio of the reference probe | 34.2 | 3.3 | 7.56 | 207.4 | 42.7 | 34.7 | 1,659 |
| Its carrier share 0.10 | 34.2 | 3.3 | 4.78 | 131.2 | 42.7 | 34.7 | 1,659 |
| Its slowest step 16 bit/s | 34.2 | 3.3 | 7.56 | 75.3 | 42.7 | 34.7 | 1,659 |
| Its dish 1.20 m | 27.0 | 7.6 | 3.31 | 90.8 | 42.7 | 23.2 | 1,113 |
| Its sender 20 W | 34.2 | 3.3 | 11.95 | 327.9 | 90.7 | 42.8 | 1,725 |
| Without coding | 34.2 | 3.3 | 7.56 | 99.6 | 42.7 | 34.3 | 1,599 |
| Without a spare | 34.2 | 3.3 | 7.56 | 207.4 | 42.7 | 28.9 | 1,232 |

| Figure | Formula |
|---|---|
| `gain`, `beam` | `0.6 (π D f/c)²`, and `70° · c/(f D)`. A whip has 0 dBi |
| `reach` at each step | GNC-M16, into the station of the plan: the distance at which either the data can no longer be read, at 9.6 dB for each bit without coding and 3.0 with, or the carrier no longer held, at 10 dB in the station's loop, whichever comes first. A station's gain in GNC-M16 is for 2.3 GHz, and in another band it goes with the square of the frequency. 3.2 dB are lost between sender and dish (R). Above 40 bit/s 2 dB are held back for weather |
| `dry_mass` | `k (sender + 1.4 + 2 with a transponder + 0.2 with coding) + 8.2 kg + antenna`, `k` 2 with a spare. Sender `0.02 + 1.9 P` at 108 MHz, else `0.5 + 0.10 P^1.35`. Antenna `0.8 + 2.4 · π D²/4`, a whip 0.3 (R) |
| `power` | `4 P + 8.7 W`, and 2 with a transponder. Without the sender what is left |

**Stations** are Sites, and what each hears is in GNC-M16 by its year. The Bench judges with those that the agency has or has begun (CAM 2.7).

| Channel | Shown as | Type | States | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `sender` | Sender | `command.switch` | `off`, `on` | `off` | yes | |
| `rate` | Data rate | `command.switch` | `step-1` to `step-8` | `step-1` | yes | |
| `set`, with `cold` | Radio set | `command.switch` | `first`, `second` | `first` | no | |
| `signal` | Signal | `measure.signal`, to −50 dBm | | | no | At the ground. The station measures it, so it is no sensor of the radio, and costs nothing |
| `heard` | Heard from the ground | `measure.signal`, to −50 dBm | | 1, 0 to 1 | no | At the vehicle |

"Switch on the sender", "the sender was switched on". "Send at step 3", "it sent at step 3".

| Line | Group | Value | Limit |
|---|---|---|---|
| `data-reach` | propellant | Greatest distance of the plan at which data are due | `reach` at the slowest step |
| `data-balance` | propellant | What the instruments make in a day, over what the radio can send in its hours of contact | 100%. Past it the recorder runs over and the oldest data are lost |
| `aim` | loads and wear | How far off its aim the vehicle may be, by GNC-M4 and M5 | Half of `beam` |

```toml
[work.build]
sender   = "= sets * (120 h + 20 h * sqrt(transmit_power / 1 W)) + coding_work"        # none 0 h, convolutional 60 h
receiver = "= sets * (100 h + 150 h * has_transponder)"
antenna  = "= 30 h + 90 h * dish_diameter^2 / 1 m^2"
assembly = "= 40 h + 8 h * sensor_count"
```

**Drawn:** a dish with a horn on three legs, or whips. **Points:** `base` (`inside`), `antenna` (`skin`).

## 9.3 Bus

`base.probe-bus`, schema `family.probe-bus/1`, file `packs/base/families/probe/bus.family.toml`. The body of a satellite or a probe: a frame, wires, a skin that keeps it warm, a brain and a memory. Physics: THP-M3 to M5, GNC-M5, FLR-M7, document 08 for dose.

**Subsystems:** `frame`, `logic`, `boxes`, `thermal`, `store`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `pointing` | Holds its aim by | `spin`, `three-axis` | `spin` | logic, frame | A spinning body keeps its axis without doing anything. One on three axes can turn a camera or paddles to where they should look, needs star and Sun sensors, 21 W more, and jets without pause |
| `spin_rate` | Turns in a minute | `spin` 1.0 to 100.0, `three-axis` 0 to 0, 0.5 | 20.0 | logic | Faster holds the aim better, and takes more propellant to turn the axis |
| `diameter`, `height` | Across, Height | 0.30 to 5.00 m, 0.10 to 5.00 m, 0.01 m | 0.90, 0.60 m | frame, thermal | Room, and skin for cells. More surface to keep warm |
| `rated_mass` | Built for | 20 to 5,000 kg, 5 kg | `auto` | frame | `auto` is the first step that holds `carried_mass` (7.4) and the bus itself |
| `box_volume` | Room in the boxes | 5 to 1,000 L, 5 L | 30 L | boxes | All that has to be shielded together: logic, recorder, radios and control boxes. Larger takes room from the rest, and more metal to shield |
| `box_wall` | Walls of the boxes | 1.0 to 30.0 mm, 0.5 mm | 1.0 mm | boxes | Thicker stands more dose. Heavier by the surface |
| `electronics` | Parts | `ordinary`, `tolerant`, `hardened` | `ordinary` | logic | Stand 10, 50 or 300 krad (F). The work on the logic goes up two and four times |
| `finish` | Skin | `black-paint`, `white-paint`, `polished-aluminum`, `blankets`, `blankets-shutters` | `black-paint` | thermal | Below |
| `heaters` | Heaters | 0 to 500 W, 1 W | 0 | thermal | Warmth where a finish isn't enough. Power |
| `data_store` | Recorder | 0 to 1,000 Mbit, 1 Mbit | 0 | store | Keeps what was measured until a station listens. A tape recorder weighs 7 kg and more, and 0 is none |
| `spares` | Spare | `none`, `cold` | `none` | logic | A second brain, switched off |

| Change | Frame, kg | Box walls, kg | Parts stand, krad | Inside, in sunlight and in long darkness, K | Power, W | Mass, kg | Work, h |
|---|---|---|---|---|---|---|---|
| **Default**: a small satellite that spins | 14.4 | 0.0 | 10 | 285 and 123 | 4 | 28.0 | 618 |
| `three-axis` | 16.0 | 0.0 | 10 | 286 and 139 | 25 | 38.7 | 922 |
| Built for 250 kg | 40.0 | 0.0 | 10 | 285 and 123 | 4 | 70.4 | 686 |
| `white-paint` | 14.4 | 0.0 | 10 | 208 and 122 | 4 | 28.0 | 618 |
| `polished-aluminum` | 14.4 | 0.0 | 10 | 409 and 252 | 4 | 28.0 | 618 |
| `blankets` | 14.4 | 0.0 | 10 | 331 and 286 | 4 | 28.0 | 618 |
| `blankets-shutters` | 14.4 | 0.0 | 10 | 252 and 270 | 4 | 29.2 | 702 |
| Heaters 40 W | 14.4 | 0.0 | 10 | 288 and 150 | 44 | 28.0 | 618 |
| Box walls 5 mm | 16.0 | 6.3 | 10 | 285 and 123 | 4 | 36.9 | 648 |
| Box walls 11 mm | 17.6 | 15.6 | 10 | 285 and 123 | 4 | 48.9 | 689 |
| `tolerant` parts | 14.4 | 0.0 | 50 | 285 and 123 | 4 | 28.0 | 918 |
| `hardened` parts | 14.4 | 0.0 | 300 | 285 and 123 | 4 | 28.0 | 1,518 |
| Recorder for 4 Mbit | 16.0 | 0.0 | 10 | 285 and 127 | 8 | 38.5 | 772 |
| A cold spare of the logic | 15.2 | 0.0 | 10 | 285 and 123 | 4 | 32.4 | 920 |

**The skin decides how warm it is inside.** The table shows two cases for a bus with 30 W in it: sunlight at Earth's distance, and long darkness or a place far from the Sun. Electronics work from 253 to 323 K and live from 233 to 343 (document 06). Paint is right near the Earth, where the shade lasts half an hour, and lets a probe freeze. Blankets hold the warmth of its own 60 W at 120 au, and are too warm near the Earth. Shutters open when it gets warm and do both, for 5 kg on each square meter of shutter and 80 hours. The table lets `rated_mass` settle for 60 kg carried.

| Figure | Formula |
|---|---|
| `warm`, `dark` | Balance of a surface `A` that sees the Sun with a quarter: `σT⁴ = (α S/4 + W/A)/ε` for a paint. Under blankets `σT⁴ = (0.03 σT_o⁴ + W/A)/(0.03 + w)`, `T_o` the same balance of the outer layer without `W`, `w` 0 or, with shutters on 8% of the surface, 0.059 open and 0.008 shut (F). `α` and `ε` aged, THP-M3: 0.92 and 0.87, 0.25 and 0.91, 0.20 and 0.05, 0.55 and 0.63. `W` is `carried_power` (7.4) and what the bus itself draws |
| `dose` | Of the plan, behind `box_wall` (document 08) |
| `surface_area`, `room` | `π d h + π d²/2`, and `π d² h/4 − box_volume` |
| `boxes_needed` | `(boxed_mass + recorder + logic) / 1,200 kg/m³` (F) |
| `dry_mass` | `0.265 M + shutters + boxes + sensors + recorder + logic`, `M` the rated mass: frame 0.16, wires 0.07, warmth 0.035. Shutters `5 kg/m² · 0.08 surface_area`. Boxes `6 V^(2/3) (box_wall − 1 mm) · 2,700 kg/m³`. Sensors 1.0 kg, or 7.0 on three axes. Recorder `7 + 4.2e-4 sqrt(bits)`. Logic 3.1 kg with `spin`, 5.2 on three axes, twice with a spare (R) |
| `power` | 4 W, 25 on three axes, 4 more with a recorder, and the heaters |

| Reason | When | What the Bench says |
|---|---|---|
| `boxes-fill-it` | `box_volume` is more than half of the bus | These boxes take {boxes} L of {volume}. |

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `aim` | Points at | `command.switch` | `free`, `earth`, `sun`, and `target` with `three-axis` | `free` | yes | What its jets hold it to. `target` is set by the flight's Procedure |
| `heaters`, over 0 W | Heaters | `command.switch` | `off`, `on` | `on` | no | |
| `recorder`, with one | Recorder | `command.switch` | `off`, `record`, `play` | `off` | no | |
| `brain`, with `cold` | Brain | `command.switch` | `first`, `second` | `first` | no | It changes over by itself when the first stops answering |
| `inside_temp` | Inside | `measure.temperature` | to 400 K | 1, 1 to 4 | yes | |
| `sun_angle` | Sun angle | `measure.angle` | to 180° | 1, 1 to 2 | yes | |
| `spin`, with `spin` | Spin | `measure.turn` | to 1.5 times `spin_rate` | 1, 0 to 1 | no | |
| `dose` | Dose | `measure.dose` | to twice what the parts stand | 0, up to 1 | no | |

"Point at the Earth", "it pointed at the Earth". "Play back the recorder", "the recorder was played back".

| Line | Group | Value | Limit |
|---|---|---|---|
| `bus-load` | loads and wear | `carried_mass` and itself | `rated_mass` |
| `boxes-full` | mass | `boxes_needed` | `box_volume` |
| `inside-warm`, `inside-cold` | heat | Hottest and coldest inside in the plan | 323 K and 253 K (document 06) |
| `parts-dose` | dose | `dose` at the end of the plan | What the parts are built for. Where a unit gives up differs from one to the next (document 08) |
| `recorder-full` | propellant | Most that it holds in the plan | `data_store` |

```toml
[work.build]
frame    = "= 100 h + 2 h * frame_mass / 1 kg"
logic    = "= 300 h * parts_work * brains * pointing_work"       # 1, 2 or 4; 1 or 2; 1 with spin, 2 on three axes
boxes    = "= 60 h + 4 h * box_wall_mass / 1 kg"
thermal  = "= 40 h + 3 h * thermal_mass / 1 kg + 80 h * has_shutters"
store    = "= 150 h * has_recorder"
assembly = "= 80 h + 8 h * sensor_count"
```

**Drawn:** a drum or a box with eight sides, in its finish. **Points:** `lower_ring`, `inside`, `skin`, `top`.

## 9.4 Capsule

`base.capsule`, schema `family.capsule/1`, file `packs/base/families/capsule/capsule.family.toml`. What comes back through the air: a blunt body with a shield, and once the crew cabin's Study is done, a place where a person lives. The cabin suit is part of it (GDD 11.2). Physics: AER-M9 to M17, CRW-M1 to M19, STR for the frame.

**Subsystems:** `frame`, `shield`, `retro`, `landing`, and with a crew `cabin` and `escape`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `base_diameter` | Base, across | 0.50 to 6.00 m, 0.01 m | 1.90 m | all | Room, and a gentler entry for the same mass. Mass goes up with the 3.5th power |
| `cap_radius` | Roundness of the shield | 0.30 to 10.00 m, 0.01 m | 2.03 m | shield, frame | A flatter shield takes less heat from the air. At its edge it gets hotter |
| `top_diameter` | Top, across | 0.20 to 4.00 m, 0.01 m | 0.80 m | frame | Room for parachutes in the neck, under a heavier lid |
| `side_angle` | Slope of the side | 5.0 to 45.0°, 0.5° | 20.0° | frame | Steeper is shorter. Too upright, and the side meets the hot air |
| `shield` | Shield | `beryllium`, `ablator` | `beryllium` | shield | Beryllium soaks the heat up, and is enough for a hop. An ablator chars and carries it away, and lasts for one entry |
| `shield_thickness` | Shield, thick | `beryllium` 5 to 100 mm, `ablator` 10 to 150 mm, 1 mm | 26 mm, 40 mm | shield | Cooler behind it. Mass |
| `balance_offset` | Balance off center by | 0 to 0.30 m, 0.01 m | 0 | frame | Lead at the rim makes it fly at an angle and lift. Turned one way or the other it can steer, and the load drops. Mass, and jets that know what they do |
| `retro_pack` | Retro motors | `none`, `fitted` | `fitted` | retro | Small fixed motors under the shield that bring it down from orbit |
| `retro_motors` | How many | `none` 0 to 0, `fitted` 1 to 6, 1 | 3 | retro | They fire one after the other. With three, two are still enough from a low orbit |
| `retro_impulse` | Together | `none` 0 to 0, `fitted` 10 to 2,000 kN s, 1 kN s | 133 kN s | retro | Comes down from higher. Mass |
| `landing_bag` | Landing bag | `none`, `fitted` | `fitted` | landing | The shield drops 1.2 m on a skirt of cloth and cushions the fall. 6% of the mass |
| `cabin` | Cabin | `none`, and with the technology `crew-cabin` also `crew-cabin` | `none` | cabin, frame, escape | A place for people |

**With `crew-cabin`** there are seven more. Without it their ranges are 0 to 0, `gas` has the single name `none`, and the Bench shows none of them.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `crew` | People | 1 to 1 in release 1, 1 to 3 from release 2 on, 1 | 1 | cabin | Each needs 1.0 m³ of room at least (F), 152 kg with suit, seat and panels, and everything below. Release 1 draws no figure in a suit, so a cabin of its own has one seat, which the executive producer decided on 30 December 2026 ([Crew, 7.3](../crew/07-building-it.md#73-does-release-1-show-a-figure-in-a-suit)) |
| `cabin_pressure` | Pressure | 0.30 to 1.01 bar, 0.01 bar | 0.35 bar | cabin | Higher needs a stronger wall, 12 kg for a bar and a cubic meter (F) |
| `gas` | Air | `oxygen`, `oxygen-nitrogen` | `oxygen` | cabin | Oxygen alone is simple and light, and a fire grows eleven times as fast. Nitrogen calms a fire, the more of it the higher the pressure, and takes a second bottle and a regulator that watches both |
| `stores` | Stores for | 0.5 to 30.0 days, 0.5 | 1.0 day | cabin | Oxygen, water and food. Mass for each day |
| `absorber` | Lithium hydroxide | 0.5 to 200.0 kg, 0.1 kg | 2.0 kg | cabin | Takes up what the crew breathes out, 1.57 kg for a person and a day |
| `escape_thrust` | Escape tower | 0 to 2,000 kN, 1 kN | 231 kN | escape | Pulls the capsule off a rocket that fails, for 0.78 s (PRP-M14). The tower weighs 3.7 times its powder and is dropped on the way up. Without one a crew has no way off |
| `couch_stroke` | Couch gives by | 0 to 0.50 m, 0.01 m | 0.15 m | cabin | Softens a hard landing. 10 kg for 0.1 m and person (F) |

| Change | Frame, kg | Shield, kg | Retro motors, kg | Cabin, crew and life support, kg | Capsule, kg | With escape tower, kg | Work, h |
|---|---|---|---|---|---|---|---|
| **Default**, without a crew | 146 | 159 | 128 | 0 | 664 | 664 | 2,314 |
| Base 2.40 m, cap radius 2.56 m, top 1.00 m | 312 | 254 | 128 | 0 | 988 | 988 | 3,158 |
| `ablator`, 40 mm | 146 | 68 | 128 | 0 | 567 | 567 | 2,211 |
| No landing bag | 146 | 159 | 128 | 0 | 620 | 620 | 2,254 |
| Retro impulse 200 kN s | 146 | 159 | 187 | 0 | 723 | 723 | 2,314 |
| Balance off center by 60 mm | 146 | 159 | 128 | 0 | 711 | 711 | 2,314 |
| `crew-cabin` for one, of `base.first-hop` | 146 | 159 | 0 | 224 | 773 | 1,069 | 4,289 |
| The same for 3 days, `absorber` 6 kg | 146 | 159 | 0 | 288 | 841 | 1,137 | 4,289 |
| The same with `oxygen-nitrogen` at 1.01 bar | 146 | 159 | 0 | 243 | 793 | 1,089 | 4,289 |
| The same with 2 people, base 2.30 m, `cap_radius` 2.46 m, `absorber` 4 kg | 275 | 233 | 0 | 431 | 1,241 | 1,537 | 5,769 |

| Figure | Formula |
|---|---|
| `height` | Three pieces, from below: the cap of the shield, `s = cap_radius − sqrt(cap_radius² − base_diameter²/4)`; a cone, `(base_diameter − top_diameter)/(2 tan side_angle)`; and a neck for the parachutes, a cylinder of `top_diameter`, 0.60 m high (F) |
| `shield_area`, `side_area` | `2π cap_radius s`, and the walls of cone and neck without the lid |
| `surface_area` | Both, and the lid, `π top_diameter²/4` |
| `volume` | Of all three pieces. A cabin takes 46% of it, and the rest is room for boxes (7.7) |
| `dry_mass` | With the crew aboard, `(frame + shield + side + 105 kg + cabin + people) (1 + balance_offset/(0.35 base_diameter)) + bag + retro` |
| Its parts | Frame `169 (surface_area/12.91 m²)^1.73` (R, through three capsules). Shield `1.1 ρ shield_area shield_thickness`, ρ 1,850 or 513 kg/m³ (AER-M17). Side `8.1 kg/m² · side_area` for shingles and blankets, and 30 kg/m² for the lid (F). 105 kg are wires, switches and instruments. People `n (152.1 kg + 100 kg/m · couch_stroke)`. Bag 6% of what stands before it in the formula and of 230 kg for what is put into the capsule. Retro `10 kg + 2 m_p`, `m_p = retro_impulse/(230 s · g0)`. The factor with `balance_offset` is lead at the rim (F) |
| `tower_mass` | `3.7 escape_thrust · 0.78 s/(230 s · g0)`. It is no part of `dry_mass` |
| Mass of the cabin | `1.47 m_O2 + 5.9 sqrt(4.4 m_O2) + 0.96 V + 4 V^(2/3) + 2.2 n + 1.2 m_LiOH + 1.25 m_w + m_O2 + 0.9 n · days + 12 p V`, and `8 + 0.3 V` with nitrogen (R, the last two F). `V` is 46% of the volume. `m_O2 = 1.3 (1.0 n + 0.35) · days`, `m_w = 14.95 n · days`, of which 12.2 is evaporated to cool the cabin, as in Mercury |
| `power` | 40 W, with a crew `50 + 63 n` more: 20 for the lights, 30 for pumps and regulators and 63 for the fans of each suit (9.1) |
| `entry_load`, `shield_back` | AER-M13 and M17 for the plan. `lift` 0 without `balance_offset`, else by AER-M9 from the angle at which the capsule balances |
| `escape_load` | `escape_thrust` over the weight of all that it pulls, which is everything above the joint under the capsule and the tower itself: 19 g for `base.first-hop` |
| `oxygen_share` | 1 for `oxygen`. For `oxygen-nitrogen` the regulator holds 200 hPa of oxygen in what the crew breathes in, as at sea level: `200 hPa/(cabin_pressure − 63 hPa)`, at most 1 (F) |
| `fire_growth` | CRW-M9: `(oxygen_share/0.21)² (cabin_pressure/101.3 kPa)^(2/3)` |

**On the pad** the cabin holds ordinary air, in every design. The suit holds oxygen from the closing of the hatch, so the crew breathes it from then on. On the way up the cabin lets its air out until `cabin_pressure` is reached. No crew in this game sits on the ground in a cabin full of oxygen (CRW-M9).

| Reason | When | What the Bench says |
|---|---|---|
| `cap-too-round` | `cap_radius` is less than half the base | A shield of this roundness is narrower than the base. |
| `top-too-wide` | The top is as wide as the base | The side would lean outward. |
| `cabin-too-small` | Less than 1.0 m³ of cabin for each person | {n} people need {needed} m³, and this cabin has {room}. |

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `retro_fire`, with `fitted` | Fire retros | `command.guarded` | `safe`, `lit` | `safe` | yes | One after the other, 5 s apart |
| `retro_drop`, the same | Drop retros | `command.guarded` | `held`, `gone` | `held` | yes | |
| `tower_arming`, with a crew and over 0 kN | Tower | `command.switch` | `safe`, `armed` | `safe` | yes | Safe, the tower can't fire |
| `tower_fire`, the same | Fire tower | `command.guarded` | `ready`, `fired` | `ready` | yes | Pulls the capsule away for 0.78 s. It doesn't part the joint below: that is an order of its own (8.4). A limit of a Procedure may give both |
| `tower_jettison`, the same | Let tower go | `command.guarded` | `held`, `gone` | `held` | yes | |
| `tower_on`, the same | Tower on | `measure.state` | | | no | A contact in the capsule, which is still there when the tower and its channels have gone |
| `bag`, with `fitted` | Bag | `command.switch` | `in`, `out` | `in` | no | Lets the shield down on its skirt, under the parachute. Only the ground crew folds it again |
| `lights`, with a crew | Lights | `command.switch` | `off`, `on` | `off` | no | |
| `oxygen`, with a crew | Oxygen | `command.switch` | `shut`, `open` | `shut` | no | Feeds suit and cabin. The regulator holds `cabin_pressure` |
| `fan`, with a crew | Fan | `command.switch` | `off`, `on` | `off` | no | Moves the air through the lithium hydroxide. Without it carbon dioxide gathers around the face (CRW-M7) |
| `fan_set`, with a crew | Fan in use | `command.switch` | `first`, `second` | `first` | no | There are two, and one runs |
| `fan_turns`, with a crew | Fan turns | `measure.state` | | | no | The one in use turns |
| `vent`, with a crew | Air inlet | `command.switch` | `shut`, `open` | `shut` | no | Lets outside air in, once there is some |
| `shield_temp` | Heat shield | `measure.temperature` | to 1,500 K | 1, 0 to 3 | no | At its back |
| `outside_pressure` | Air pressure | `measure.pressure` | to 1.1 bar | 1, 1 to 2 | no | |
| `down` | Down | `measure.state` | | | no | It lies on water or ground |
| `cabin_pressure`, with a crew | Cabin | `measure.pressure` | to 1.2 bar | 2, 1 to 3 | yes | |
| `oxygen_pressure`, with a crew | Oxygen part | `measure.pressure` | to 1.1 bar | 1, 1 to 3 | yes | Its own share of the pressure |
| `co2_pressure`, with a crew | CO₂ part | `measure.pressure` | to 0.04 bar | 1, 1 to 3 | yes | The same |
| `cabin_temp`, with a crew | Cabin temp. | `measure.temperature` | to 350 K | 1, 0 to 2 | no | |
| `oxygen_level`, `water_level`, with a crew | Oxygen left, Water left | `measure.level` | to 1 | 1, 1 to 2 | yes | |

"Fire the retros", "the retros were fired". "Drop the retros", "the retros were dropped". "Arm the tower", "the tower was armed". "Fire the tower", "the tower was fired". "Let the tower go", "the tower was let go". "Let the landing bag out", "the landing bag was let out".

"Change to the second fan", "it changed to the second fan".

**Rows:** `oxygen`, `oxygen_pressure`, `fan`, `fan_set`, `fan_turns`, `co2_pressure`; `oxygen_level`, `water_level`, `cabin_temp`, `lights`; `vent`, `outside_pressure`, `cabin_pressure`, `shield_temp`, `down`; `tower_arming`, `tower_fire`, `tower_jettison`, `tower_on`, `bag`; `retro_fire`, `retro_drop`.

**Three instruments in a cockpit work without power,** by the rules of 1.8. Each is there with a crew cabin, unless the player takes it off, and each is read by the person who sits before it.

| Instrument | Moved by | Channel | Full scale |
|---|---|---|---|
| Altimeter | A closed can that swells as the air thins. It shows a height, by the air of an ordinary day | `altimeter` (`measure.pressure`, drawn as a height) | 30 km. Above it the needle rests |
| Gauge for cabin pressure | A bent tube | `cabin_gauge` | 1.2 bar |
| Hand compass | The Earth's field. It points where the field does, which near a coil or in orbit isn't north | `compass` (`measure.angle`) | 360° |

The wrist watch belongs to the person. It runs on a spring, shows the time and takes the time between two presses, and is no channel, like the clock in the blockhouse.

| Line | Group | Value | Limit |
|---|---|---|---|
| `shield-back` | heat | Hottest at the back of the shield | Beryllium 1,100 K. Ablator 533 K, where the glue lets go (AER-M17) |
| `shield-left` | heat | Shield left after charring at its worst place | 5 mm (F) |
| `entry-load` | loads and wear | Greatest load | What frame and shield are built for: 25 g (F). With a crew `crew-load` (7.6) is closer |
| `way-down` | propellant | For a plan in orbit: what the retros give over what the return needs, with one motor of the pack missing | At least 100% |
| `escape` | loads and wear | With a crew: `0.7 · air_pressure · π base_diameter²/4 + 5 g0 · (all that it pulls)`, with the vehicle's greatest air pressure. That much it takes to get clear of a rocket that still pushes (F) | `escape_thrust`. Without a tower the line is past its limit and says "nothing pulls the crew away" |
| `landing` | loads and wear | The shock of landing by CRW-M12, with the bag and the couch's stroke | 1.0, with a crew. 40 g without one (F) |
| `oxygen`, `carbon-dioxide`, `water`, `food` | consumables | When each runs out, against the end of the plan ([10.6](10-wear-teardown-life-support.md#106-the-clocks)) | The end of the plan, and one day more in orbit |
| `crew-dose` | dose | What the plan gives the crew, behind this hull | What is left of the budget of the person who has least left: 600 mSv in a career, and 250 mGy-Eq in 30 days (CRW-M17) |

```toml
[work.build]
frame    = "= 300 h + 90 h * surface_area / 1 m^2 * cabin_work"                      # none 1, crew-cabin 2
shield   = "= (100 h + 80 h * shield_area / 1 m^2) * shield_work + 15 h * side_area / 1 m^2"   # beryllium 1.3, ablator 1.0
retro    = "= 40 h * retro_motors"
landing  = "= 60 h * has_bag"
cabin    = "= has_cabin * (400 h + 330 h * crew)"
escape   = "= 300 h * has_escape"
assembly = "= 200 h + 8 h * sensor_count"
```

**Drawn:** by its five dimensions, the side in shingles, a hatch and a window with a crew, the tower as three legs. **Points:** `lower_ring`, `inside`, `skin`, `top`.

## 9.5 Instrument

`base.instrument`, schema `family.instrument/1`, file `packs/base/families/instruments/instrument.family.toml`. One family with a choice of what it is. What an instrument teaches the agency is in WLD-M6, and it counts when its data have reached the ground.

**Subsystems:** `instrument`, `boom`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `type` | Instrument | The sixteen below | `pressure-gauge` | all | What it is. Not a trade, so no other type is the price of this one |
| `copies` | Copies | 1 to 4, 1 | 1 | instrument | Two settle whether a jump is real. Mass and power |
| `aperture` | Lens, across | `camera` 10 to 500 mm, else 0 to 0, 1 mm | 30 mm | instrument | Sees finer. Heavier by its square |
| `boom` | On a boom of | `magnetometer` 0 to 15.0 m, else 0 to 0, 0.1 m | 0 | boom | Away from the vehicle's own field. Mass, and one more thing to swing out |

| Name | What it reads | Its channel, and the end of its scale | Mass, kg | Power, W | Bits a second | Work, h |
|---|---|---|---|---|---|---|
| `pressure-gauge` | Pressure of the upper air | `pressure`, 0.010 bar | 1.5 | 3.0 | 200 | 90 |
| `ultraviolet-spectrograph` | The Sun in ultraviolet, and ozone | `count_rate`, 100,000 a second | 9.0 | 6.0 | 400 | 330 |
| `grenades` | Wind and temperature up to 90 km, from sound | none | 27.2 | 1.0 | 50 | 180 |
| `particle-counter` | Dose rate, region by region | `dose_rate`, 1,000 mGy/h | 1.6 | 0.7 | 20 | 110 |
| `camera` | Pictures | none | 4.8 | 10.7 | 8,300 | 370 |
| `horizon-scanner` | Where the edge of the Earth is | `angle`, 90° | 2.7 | 6.0 | 20 | 150 |
| `sun-sensor` | Where the Sun is | `angle`, 180° | 0.5 | 0.5 | 10 | 60 |
| `temperature-panel` | Temperature at one place of the hull | `temperature`, 1,200 K | 1.0 | 0.5 | 10 | 60 |
| `dust-panel` | Hits by meteoroids | `count_rate`, 10 a second | 1.7 | 0.7 | 5 | 110 |
| `plasma-probe` | Speed and density of the solar wind | `speed`, 1,000 km/s | 3.0 | 3.0 | 8 | 280 |
| `magnetometer` | Magnetic field | `field`, 60,000 nT | 2.9 | 2.1 | 6 | 230 |
| `low-energy-ions` | Slow ions, which tell the inside of the bubble from the outside | `count_rate`, 10,000 a second | 3.3 | 2.2 | 4 | 280 |
| `cosmic-ray-telescope` | Fast particles from outside | `count_rate`, 100 a second | 3.2 | 2.2 | 4 | 280 |
| `plasma-wave-receiver` | Radio noise of the plasma, and so its density | `count_rate`, 100,000 a second: the tone of the plasma | 1.4 | 1.6 | 4 | 180 |
| `ultraviolet-photometer` | Glow of hydrogen, and so where the nose of the bubble is | `count_rate`, 10,000 a second | 0.7 | 0.7 | 1 | 110 |
| `entry-package` | Heat, pressure and load on a payload that comes back | none | 4.0 | 5.0 | 200 | 130 |

- **The camera** has a lens of 30 mm here. It weighs `4 kg + 880 aperture²`, draws `8.5 W + 0.45 W/kg`, and tells two points apart that are `1.22 · 550 nm / aperture` radians from each other: 22 m from 1,000 km up.
- **The magnetometer** reads the field of its own vehicle too. It is off by `0.03 nT + 10 nT / boom³`, with `boom` in meters and at least 0.5 (F). A boom weighs `1.0 kg + 0.34 kg/m`. Between the stars the field is about 0.4 nT.

| Boom, m | What the field is off by, nT | Mass with the boom, kg |
|---|---|---|
| 0.0 | 80.03 | 2.9 |
| 1.0 | 10.03 | 4.2 |
| 2.0 | 1.28 | 4.5 |
| 5.2 | 0.10 | 5.6 |
| 10.0 | 0.04 | 7.2 |

Mass and power are those of real instruments (R, 6.6), bits and hours are first figures. The type names are those of the campaign (CAM 2.3 and 2.4).

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `on` | The instrument's name | `command.switch` | `off`, `on` | `off` | yes | |
| `boom_out`, with a boom | Boom | `command.guarded` | `folded`, `out` | `folded` | yes | Swings it out, for good |
| One reading, by `type`: `pressure`, `temperature`, `angle`, `field`, `speed`, `dose_rate`, `count_rate` | The instrument's name | `measure.pressure` and so on, `dose_rate` is `measure.dose-rate` and `count_rate` is `measure.count-rate` | the column "Its channel" | 1 for each copy, 0 to 1 | no | What it measures at this moment. The Record keeps the whole data |

The file holds all seven, each with an `if` such as `if = "reads_field > 0"`, a constant that hangs on `type`. The end of the scale is a constant that depends on `type`. Camera, grenades and entry package have no reading.

"Switch on the magnetometer", "the magnetometer was switched on". "Swing out the boom", "the boom was swung out".

One line: `bits`, group propellant, value the bits it makes in a day, no limit. `data-balance` of the radio judges the sum.

```toml
[work.build]
instrument = "= copies * (type_work + 3000 h * aperture / 1 m)"      # the column above less the assembly, and 250 h for the camera
boom       = "= 20 h * has_boom"
assembly   = "= 30 h + 8 h * sensor_count"
```

**Drawn:** a box of its mass at 400 kg/m³ with a window, a horn or a lens, and the boom as a folding lattice. **Points:** `base` (`inside`), `window` (`skin`).
