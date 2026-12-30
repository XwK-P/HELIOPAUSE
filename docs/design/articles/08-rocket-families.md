# 08 Rocket families

The parts that turn an engine and two tanks into a rocket: hull, guidance, parachutes, joints, fairing, jets and the solid motor. Rules that hold for all of them, such as mounting hours and values that switch off, are in [7.2](07-vehicles.md#72-what-documents-08-and-09-leave-out-because-it-is-always-the-same). All numbers come from [check_families.py](checks/check_families.py).

## 8.1 Section of the hull

`base.hull-section`, schema `family.hull-section/1`, file `packs/base/families/structure/hull-section.family.toml`. A round wall between two rings: a cylinder, a cone, or a nose. It holds what a tank doesn't: the frame that takes the engine's push, the fins, and room for boxes. Physics: STR-M1 to M3, AER-M8.

**Subsystems:** `shell` (wall and rings), `frame` (the frame that carries engines), `fins`, `ballast`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `material` | Metal | `al-2219`, `steel-304l`, `ti-6al-4v` | `al-2219` | shell | Steel stands more heat and weighs more. Titanium stands heat and is light, for 2.5 times the work |
| `construction` | Construction | `plain`, `stiffened` | `plain` | shell | Ribs on the inside carry load without buckling. They take 2.2 times the work, and on a small section the thinnest sheet weighs as much with them as without |
| `lower_diameter` | Lower end, across | 0.20 to 10.00 m, 0.01 m | 1.10 m | all | Wider: more room, more drag, more skin |
| `upper_diameter` | Upper end, across | 0 to 10.00 m, 0.01 m | 1.10 m | shell, ballast | 0 makes a nose |
| `length` | Length | 0.10 to 30.00 m, 0.01 m | 0.85 m | shell, ballast | Longer: more room, and a nose that cuts the air better. More mass |
| `skin` | Skin | `al-2219` 1.6 to 20.0 mm, `steel-304l` 0.4 to 20.0 mm, `ti-6al-4v` 0.5 to 20.0 mm, 0.1 mm | `auto` | shell | Thicker carries more, and warms more slowly in the air. Heavier |
| `engines` | Engines it carries | `none`, `one`, `two`, `three`, `four`, `five`, `seven`, `nine` | `none` | frame | Seven and nine stand with one in the middle (PRP-M13) |
| `frame_thrust` | Thrust it carries | `none` 0 to 0, else 10 to 20,000 kN, 1 kN | 120 kN | frame | More mass in the frame, or a frame that bends |
| `fins` | Fins | `none`, `three`, `four` | `none` | fins | Fins keep the nose ahead. They weigh, drag, and in a side wind ask more of the steering |
| `fin_span`, `fin_root`, `fin_tip` | Fin: out from the hull, length at the hull, length at the tip | `none` 0 to 0, else 0.10 to 5.00 m, 0.01 m. `fin_tip` from 0 | 0.60, 1.00, 0.60 m | fins | As above |
| `rudders` | Rudders | `none`, and with fins also `fitted` | `none` | fins | The outer edge of each fin turns, coupled with the vanes or the gimbal of the unit that steers. Side force from the air, as long as there is air. 3 kg and 20 hours for each fin (F) |
| `ballast` | Ballast | `none`, `water` | `none` | ballast | Water in a bag, which a rocket can let go in flight. It holds the nose ahead, and costs height |
| `ballast_mass` | Water, at most | `none` 0 to 0, `water` 10 to 20,000 kg, 10 kg | 500 kg | ballast | How much of it is filled is a value of the plan |

`auto` gives the thinnest skin that carries `line_load` (7.4) with a factor of 1.4, and never less than the thinnest sheet of the metal (STR-M2). Fins have a fixed outline: the edge at the tail is straight across.

| Change | Skin, mm | Set by | Holds, kN/m | Room, m³ | Dry mass, kg | Work, h |
|---|---|---|---|---|---|---|
| **Default**: a plain ring | 1.6 | thinnest sheet | 56 | 0.81 | 24.0 | 232 |
| Twice as long | 1.6 | thinnest sheet | 56 | 1.62 | 48.1 | 364 |
| `steel-304l` | 0.8 | load | 27 | 0.81 | 33.4 | 194 |
| `ti-6al-4v` | 0.9 | load | 20 | 0.81 | 21.1 | 520 |
| `stiffened` | 1.6 | thinnest sheet | 146 | 0.81 | 24.0 | 391 |
| Skin 3.0 mm | 3.0 | the player | 249 | 0.81 | 45.0 | 232 |
| 1.80 m wide at both ends | 1.6 | thinnest sheet | 27 | 2.16 | 39.3 | 316 |
| Water ballast, 500 kg | 1.6 | thinnest sheet | 56 | 0.81 | 42.0 | 322 |
| The tail of the sounding rocket: 1.30 m, frame for 120 kN, four fins | 1.6 | thinnest sheet | 56 | 1.24 | 85.0 | 690 |
| The same with rudders | 1.6 | thinnest sheet | 56 | 1.24 | 97.0 | 770 |

The table sizes the wall for 20 kN/m. The ribs of `stiffened` earn their work once a plain wall is thicker than the thinnest sheet: at 63 kN/m, for a tail 1.78 m across, a plain wall needs 2.3 mm and holds 67, and a stiffened one of 1.6 mm holds 90.

| Figure | Formula |
|---|---|
| `skin_needed` | STR-M2, `t = sqrt(1.4 N R / (0.605 γ E))` with its γ, `R` the larger radius. `stiffened`: γ = 1. Never under `1.4 N / F_ty` |
| `load_held` | `min(0.605 γ E t²/R, F_ty t) / 1.4` with the skin as built |
| `dry_mass` | `1.80 ρ A t + 2.55e-4 frame_thrust + 9.2 n_fins fin_area + (3 kg n_fins, with rudders) + (3 kg + 0.03 ballast_mass, with water)`. The first two are STR-M2 and M3, the fins R, the bag F |
| `fin_area` | Of one fin, `(fin_root + fin_tip)/2 · fin_span` |
| `rudder_force` | `0.9 q δ fin_area` for a pair, `q` the air pressure and `δ` the steering angle in radians: rudders of 15% of a fin (F) |
| `area`, `volume` | Those of the cone: `A = π (d1+d2)/2 · sqrt(L² + ((d1−d2)/2)²)`, `V = π L (d1² + d1 d2 + d2²)/12` |

| Reason | When | What the Bench says |
|---|---|---|
| `no-skin-holds` | `auto` needs more than 20 mm | As for a tank (4.6) |
| `water-does-not-fit` | The water takes more than 85% of `volume` | {mass} kg of water need {volume} m³, and this section has {room}. |

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `water_valve`, with `water` | Water valve | `command.guarded` | `shut`, `open` | `shut` | yes | Lets the water go, for good. A bottle of gas squeezes the bag empty in 20 s at a steady flow (F), up or down |
| `water_level`, with `water` | Water left | `measure.level` | to 1 | 1, 1 to 2 | yes | Share of `ballast_mass` |
| `skin_temp` | Skin | `measure.temperature` | to 1,200 K | 0, up to 2 | no | A meter behind the lower or pointed end |
| `skin_strain` | Skin strain | `measure.strain` | to 0.005 | 0, up to 4 | no | As on a tank |

The valve says "Let the water go" and "the water was let go".

| Line | Group | Value | Limit |
|---|---|---|---|
| `line-load` | loads and wear | `line_load` | `load_held` |
| `frame-load` | loads and wear | `thrust_carried` | `frame_thrust` |
| `skin-heat` | heat | Hottest skin of the plan (AER-M15) | 420 K for `al-2219`, 1,150 K for `steel-304l`, 670 K for `ti-6al-4v` (STR-M1) |

Bands: strength and buckling load for the first line.

```toml
[work.build]
shell    = "= (60 h + 45 h * area / 1 m^2 * ribs) * metal_work"      # ribs 1 or 2.2, metal_work 1.0, 0.8 or 2.5
frame    = "= 100 h * has_frame + 12 h * sqrt(frame_thrust / 1 kN * mount_count)"      # how many `engines` it carries
fins     = "= fin_count * (20 h + 40 h * fin_area / 1 m^2 + 20 h * has_rudders)"
ballast  = "= has_water * (40 h + 0.1 h * ballast_mass / 1 kg)"
assembly = "= 40 h + 8 h * sensor_count"
```

**Drawn:** the wall as a `shell` with a ring of 20 by 30 mm at each end, the frame as a cross of beams under the engines, and fins 30 mm thick with a rounded front edge. **Points:** `lower_ring`, `upper_ring` (not on a nose), `inside`, `skin`, and `frame` for each engine.

## 8.2 Guidance unit

`base.guidance`, schema `family.guidance/1`, file `packs/base/families/guidance/guidance.family.toml`. Boxes on a shelf: what senses the turn, what holds the program, what moves the steering, a battery for one use, and a radio that reaches as far as the range can see. The last two are here because a first rocket needs minutes of electricity before anybody has a power family (CAM 2.2). Physics: GNC-M3, M5, M9, M14, M16, THP-M13, PRP-M12.

**Subsystems:** `sensing`, `program`, `steering`, `supply`, `radio`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `inertial_unit` | Senses turning by | `none`, `free-gyros`, `platform` | `free-gyros` | sensing | Free gyros know up from down for some minutes, and measure speed roughly. A platform does both well. It weighs 50 kg in place of 14 and takes five times the work |
| `program` | Program | `none`, `clock`, `speed-cutoff`, `computer` | `speed-cutoff` | program | What it can wait for by itself, see below |
| `steering` | Steers with | `none`, `jet-vanes`, `gimbal` | `jet-vanes` | steering | Vanes of carbon in the jet cost no engine work and a little thrust, and burn away. A gimbal turns the engine and works as long as it burns |
| `steering_angle` | Steering angle | `none` 0 to 0, `jet-vanes` 1.0 to 15.0°, `gimbal` 1.0 to 10.0°, 0.5° | 10.0°, 5.0° | steering | More side force, from stronger motors that weigh and draw more. PRP-M12 ends at 15° for vanes |
| `vane_area` | Area of one vane | `jet-vanes` 0.002 to 0.200 m², else 0 to 0, 0.001 m² | 0.040 m² | steering | More side force, more drag in the jet |
| `battery_energy` | Battery | 0 to 50,000 Wh, 10 Wh | 400 Wh | supply | Silver and zinc, good for one use. Runs longer, weighs 1 kg for 130 Wh |
| `radio_power` | Radio | 0 to 50.0 W, 0.1 W | 2.0 W | radio | Reaches farther, draws four times what it sends. 0 is no radio |
| `copies` | Copies | 1 to 3, 1 | 1 | sensing, program, radio | Two tell that one is wrong, three tell which (FLR-M7). All boxes but battery and steering are there so often |

| Change | Power, W | Battery lasts, min | Radio reaches, km | Side force of a pair of vanes, share of thrust | Four vanes take from the thrust | Dry mass, kg | Work, h |
|---|---|---|---|---|---|---|---|
| **Default** | 496 | 44 | 4,072 | 0.076 | 2.5% | 69.3 | 988 |
| `platform` | 486 | 44 | 4,072 | 0.076 | 2.5% | 112.5 | 2,188 |
| `none` for the inertial unit | 246 | 88 | 4,072 | 0.076 | 2.5% | 52.5 | 688 |
| `clock` | 478 | 45 | 4,072 | 0.076 | 2.5% | 63.8 | 828 |
| `computer` | 566 | 38 | 4,072 | 0.076 | 2.5% | 94.8 | 1,988 |
| `gimbal`, 5° | 500 | 43 | 4,072 | none | none | 60.2 | 1,018 |
| Steering `none` | 293 | 74 | 4,072 | none | none | 34.3 | 668 |
| Vanes of 0.020 m² | 496 | 44 | 4,072 | 0.038 | 1.3% | 66.4 | 988 |
| Vanes turn 15°: the sounding rocket | 506 | 43 | 4,072 | 0.114 | 2.5% | 71.3 | 988 |
| Battery 3,000 Wh | 496 | 327 | 4,072 | 0.076 | 2.5% | 89.3 | 1,040 |
| Radio 10 W | 528 | 41 | 9,105 | 0.076 | 2.5% | 72.6 | 988 |
| Two copies | 931 | 23 | 4,072 | 0.076 | 2.5% | 109.7 | 1,768 |

**What a program can wait for.** A vehicle carries out its Procedure alone as far as its program allows. Any other step waits for the radio. The sheet says so beside the step: "waits for the ground".

| Name | Steps it carries out alone |
|---|---|
| `none` | None. It holds the attitude it has |
| `clock` | Steps that wait for a time |
| `speed-cutoff` | Those, and one that waits for the vehicle's own speed, such as the end of a burn |
| `computer` | Every step whose readings are aboard |

Cutting the engine at a measured speed and not by the clock took the splashdown error of the study's flight from 28 km to 7 ([SIM missions](../../simulation/missions/suborbital-mercury-redstone-3.md)). The player finds the difference as a band.

| Figure | Formula |
|---|---|
| `dry_mass` | `1.2 · copies · (unit + program + 7.7 kg if it steers + radio) + battery_energy/130 + steering`. The fifth is for trays and wires (F). R: gyros 14 kg, platform 50; clock 1.1, speed cutoff 5.7, computer 27. Radio: `5.6 kg + 0.35 radio_power`, 0 at 0 W |
| Mass of the steering | Vanes: `4 (4 kg + 0.1 kg · steering_angle + 36 vane_area)` for each engine, the angle in degrees (F). Gimbal: `237.8 (T/p_c)^0.9375` for each engine (STR-M3) |
| `power` | `copies · (unit + program + 143 W if it steers + radio) + steering`. R: gyros 250 W, platform 240; clock 2, speed cutoff 20, computer 90. Radio `14.7 W + 4 radio_power`. Vanes `40 W + 2 W · steering_angle` for each engine (F). Gimbal `50 W + 1.5 · 0.01 T R_t δ/s` for each engine: PRP-M12 at a rate of the whole angle `δ` in a second, and 50 W for its pump (F) |
| `battery_time` | `0.9 battery_energy / power` |
| `radio_reach` | GNC-M16 at 230 MHz: a whip of 0 dBi, a helix of 12 dBi and 1,500 K on the ground, 40,000 bits a second, 2 dB held back (F). Never beyond the horizon |
| `side_force` | For a pair of vanes, as a share of thrust (PRP-M12): `1.2 q_e S · 4δ/sqrt(M_e²−1) / T`, with `q_e = p_e M_e²`. For a gimbal the sine of the angle |
| `vane_loss` | What the four vanes of an engine take from its thrust while they stand straight, as a share of it (PRP-M12): `0.12 q_e S / T`. It counts in `liftoff-push`, in `speed-gained` and in every flight. Walls and frames are sized for the whole thrust |

| Reason | When | What the Bench says |
|---|---|---|
| `nothing-in-it` | All choices are `none` and both numbers 0 | There is nothing in this unit. |

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `power` | Battery | `command.switch` | `off`, `on` | `off` | yes | Wakes everything on this line. Until then no reading works, and no order acts but this one. While the pad's cable hangs on the vehicle the pad carries the load and the battery stays full |
| `gyros`, with an inertial unit | Gyros | `command.switch` | `off`, `on` | `off` | no | They run up and level themselves in 5 minutes on the pad (F). Off, nothing holds the vehicle |
| `level`, the same | Level | `measure.state` | | | no | The gyros are level |
| `zero`, the same | Zero | `command.switch` | `level`, `path` | `level` | no | From where the three angles count: the horizon and the planned heading, or the path through the air. A change of it writes the present attitude into the three settings and turns nothing |
| `stick_law`, the same | Stick | `command.switch` | `fine`, `coarse`, `direct` | `fine` | no | Up to 4°/s, up to 20°/s, or the jets as long as the stick is out (GNC-M7) |
| `pitch`, the same | Pitch | `command.setting` | −90 to 90°, 0.1° | 90° | yes | The attitude to hold |
| `yaw`, `roll`, the same | Yaw, Roll | `command.setting` | −180 to 180°, 0.1° | 0 | yes | |
| `pitch_stick`, `yaw_stick`, `roll_stick`, the same | Pitch stick, Yaw stick, Roll stick | `command.stick` | −1 to 1 | 0 | no | The rate asked for. It goes back to 0 when it is let go |
| `radio`, over 0 W | Radio | `command.switch` | `off`, `on` | `off` | no | |
| `link`, the same | Link | `measure.state` | | | no | The ground hears it, with 2 dB to spare |
| `battery_level`, over 0 Wh | Charge | `measure.level` | to 1 | 1, 1 to 2 | yes | |
| `bus_voltage` | Voltage | `measure.voltage` | to 40 V | 1, 0 to 1 | no | 28 V when all is well |
| `ram_pressure` | Ram pressure | `measure.pressure` | to 2 bar | 1, 0 to 1 | no | In a tube that faces the air |

"Count the angles from the horizon", "from the path". "Set the stick to fine", and so on. An attitude says "Pitch to 84.5°", "it pitched to 84.5°".

**Rows:** `pitch`, `yaw`, `roll`; `gyros`, `level`, `zero`, `stick_law`, the three sticks, `ram_pressure`; `power`, `bus_voltage`, `radio`, `link`, `battery_level`. The readings of `nav` stand in the first.

**What is measured aboard,** and so what a program can wait for without the ground, by the names of `nav`:

| With | Known aboard |
|---|---|
| `free-gyros` | `pitch`, `yaw`, `roll`, `turn_rate`, and by the accelerometer along the axis that GNC-M14 counts with them, `load` and `inertial_speed` |
| `platform` | Those, better, and `climb_rate` and `altitude_msl` |
| A sensor for `ram_pressure` | `q` |

How wrong each is stands in GNC-M14, row by row. The battery has no line here: the line `battery` of the vehicle counts all that hangs on it (7.6).

| Line | Group | Value | Limit |
|---|---|---|---|
| `radio-reach` | propellant | Greatest distance of the plan while an order is due | `radio_reach` or the horizon |
| `vanes-left` | loads and wear | Share of their area that the vanes still have when the engine stops. In each minute they lose 10% of what they had when new (PRP-M12) | At least 50% (document 02, section 7) |
| `gimbal-travel`, with `gimbal` | loads and wear | Travel of the hinges so far and in the plan (FLR-M2) | 2,000 rad (F) |
| `drift` | loads and wear | Angle by which the unit has lost its way at the last step that needs it (GNC-M14) | none |

Steering used up stands in `steering` (7.6).

```toml
[work.build]
sensing  = "= copies * unit_work"              # none 0 h, free-gyros 300 h, platform 1500 h
program  = "= copies * program_work"           # none 0 h, clock 40 h, speed-cutoff 200 h, computer 1200 h
steering = "= steers * 200 h * copies + steering_work * engine_count"   # jet-vanes 120 h, gimbal 150 h
supply   = "= 20 h + 0.02 h * battery_energy / 1 Wh"
radio    = "= has_radio * 80 h * copies"
assembly = "= 60 h + 8 h * sensor_count"
```

**Drawn:** a round shelf of 0.6 m with one box for each entry, sized by its mass at 500 kg/m³, and the vanes at the engine's exit. **Points:** `base` (`inside`), `whip` (`skin`), and `vanes1`, `vanes2` and so on, one for the exit of each engine of its stage.

## 8.3 Parachute pack

`base.recovery`, schema `family.recovery/1`, file `packs/base/families/recovery/recovery.family.toml`. Physics: AER-M12, SRF-M9 for the sea.

**Subsystems:** `mains`, `drogue`, `float`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `mains` | Main parachutes | 1 to 3, 1 | 1 | mains | One of three may fail and the landing is only harder. A cluster loses a tenth of its drag and weighs more |
| `main_diameter` | Main, across | 3.0 to 45.0 m, 0.1 m | 17.0 m | mains | Lands softer. Heavier, and pulls harder at first |
| `reefing` | Opens | `at-once`, `reefed` | `reefed` | mains | A line around the skirt holds the mouth small, and a cutter cuts it after a set time. So the parachute can open in faster air, and its pull comes in two parts. It takes four to five times the height, and 10 hours of work for each canopy |
| `reefed_share` | Held at | `at-once` 0 to 0, `reefed` 5 to 80%, 1% | 15% | mains | Share of the full drag while held. More pulls harder at first, less pulls harder after the cut |
| `reefed_time` | Held for | `at-once` 0 to 0, `reefed` 2.0 to 30.0 s, 0.5 s | 8.0 s | mains | From taut lines to the cut. Longer is gentler, and takes more height. AER-M12 would wait until the held canopy is full, if that is longer. Here the time is the player's, and the sheet shows what it does |
| `reefed_rating` | Held, sewn for | `at-once` 0 to 0, `reefed` 0.10 to 12.00 kPa, 0.05 kPa | 1.50 kPa | mains | Air pressure at which it may open while held. More stands a faster opening, and weighs more |
| `main_rating` | Whole, sewn for | 0.10 to 1.00 kPa, 0.01 kPa | 0.65 kPa | mains | The same for the cut, or for a parachute that opens at once |
| `drogue` | Drogue | `none`, `ribbon` | `ribbon` | drogue | A small parachute that opens first, up to Mach 2 and 15 kPa |
| `drogue_diameter` | Drogue, across | `none` 0 to 0, `ribbon` 0.5 to 10.0 m, 0.1 m | 4.0 m | drogue | Slows more. Heavier, and pulls harder |
| `drogue_rating` | Drogue, sewn for | `none` 0 to 0, `ribbon` 0.10 to 15.00 kPa, 0.05 kPa | 1.00 kPa | drogue | As for the main |
| `float_volume` | Float | 0 to 10.00 m³, 0.05 m³ | 0.75 m³ | float | Keeps up what would sink. A capsule floats without one. 0 is no float |
| `beacon_hours` | Beacon runs for | 0 to 240 h, 1 h | 24 h | float | The ship finds it (GDD 5.2). 0 is no beacon |

| Change | Lands 700 kg at, m/s | Main opens at, Pa | Pull while held, kN | Pull after the cut, kN | Of its rated loads | Height used, m | Mains, kg | Drogue, kg | Whole pack, kg | Work, h |
|---|---|---|---|---|---|---|---|---|---|---|
| **Default** | 8.2 | 868 | 8.9 | 19.7 | 82% | 362 | 12.8 | 2.8 | 42.3 | 204 |
| Main 24 m | 5.6 | 868 | 9.9 | 16.0 | 77% | 315 | 21.0 | 2.8 | 52.0 | 225 |
| Three mains of 10 m | 8.5 | 868 | 3.8 | 7.4 | 79% | 320 | 13.4 | 2.8 | 45.4 | 266 |
| Held at 30% | 8.2 | 868 | 10.5 | 11.9 | 75% | 297 | 14.7 | 2.8 | 44.6 | 209 |
| Held for 4 s | 8.2 | 868 | 8.9 | 34.1 | 120% | 222 | 12.8 | 2.8 | 42.3 | 204 |
| Held, sewn for 3 kPa | 8.2 | 868 | 8.9 | 19.7 | 69% | 362 | 14.4 | 2.8 | 44.2 | 208 |
| Whole, sewn for 1 kPa | 8.2 | 868 | 8.9 | 19.7 | 82% | 362 | 15.9 | 2.8 | 46.0 | 212 |
| Opens `at-once`, sewn for 1 kPa | 8.2 | 868 | none | 22.9 | 90% | 78 | 16.0 | 2.8 | 45.0 | 202 |
| Drogue 1.8 m | 8.2 | 2,861 | 15.9 | 14.9 | 147% | 384 | 12.8 | 0.4 | 39.5 | 198 |
| No drogue | 8.2 | 6,865 | 32.0 | 14.5 | 296% | 405 | 12.8 | 0.0 | 39.0 | 197 |
| Float of 1.00 m³ | 8.2 | 868 | 8.9 | 19.7 | 82% | 362 | 12.8 | 2.8 | 46.1 | 204 |
| No beacon | 8.2 | 868 | 8.9 | 19.7 | 82% | 362 | 12.8 | 2.8 | 34.2 | 189 |

In this table 700 kg hang on the drogue at a steady speed, 3 km up, and the main parachute takes over from there by the rule of AER-M12. "Of its rated loads" is the greater of the two shares, that while held and that after the cut. A little over 100% it still holds, because a canopy tears at about 1.5 times its rated load. At 147% it tears four times in ten, and at 296% always. "Height used" counts from taut lines until 0.6 s after the canopy is wide open, when its pull has settled. A small drogue is light, and the main parachute pays for it.

| Figure | Formula |
|---|---|
| `reefed_load`, `main_load`, `drogue_load` | The rated load of each stage by AER-M12: the greatest pull on one canopy when the stage begins at its rating, with `landing_mass` and `own_drag` (7.4) hanging on it, 3 km up for a main and 6 km for the drogue (F). A pack doesn't know the plan. At the heights of our two reference plans the loads differ from these by about 1%, and 1.5 km up those of a main are 3 to 6% smaller. `reefed_load` is absent `at-once` |
| `dry_mass` | `1.18 (mains + drogue + reefing) + 2.3 kg + float + beacon`. The drogue: `6.8e-4 F^0.80 D^0.84`, `F` its rated load in N (R). One main: `4.42e-4 D^0.84` times the mean of `F^0.80` for its two rated loads (R), because the crown works while it is held, and skirt and lines after the cut (F). `at-once` has one load. Reefing 1 kg for each main, a float `1 kg + 15 kg/m³`, the beacon `6.3 kg + 0.077 kg/h` |
| `drag_area` | `π D²/4 · C_D` for each main, C_D by AER-M12, and 0.9 of the sum for two or three |
| `landing_speed` | `sqrt(2 m g0 / (1.225 · drag_area))`, `m` what hangs on it now, whatever it was sewn for |
| `floats` | What stays above water, `1025 kg/m³ · (float_volume + tight_volume)` (7.4) |

| Reason | When | What the Bench says |
|---|---|---|
| `rated-too-high` | `reefed_rating` or `main_rating` is over the highest rated pressure of AER-M12 for a ringsail of this diameter | No canopy {diameter} m across can be sewn to open at {rating} kPa. {most} kPa is the most {stage}. In place of {stage}: "while it is held" or "when it opens whole" |

| Channel | Shown as | Type | States, or sensors | Always | Does or reads |
|---|---|---|---|---|---|
| `drogue`, with `ribbon` | Drogue | `command.guarded` | `packed`, `out` | yes | Throws the drogue out |
| `drogue_open`, the same | Drogue open | `measure.position` | 1, 1 to 2 | no | A thread in its lines tells how far it is open |
| `main` | Main | `command.guarded` | `packed`, `out` | yes | Lets the drogue go and pulls the mains |
| `main_open` | Main open | `measure.position` | 1, 1 to 2 | no | The open share of the full drag. While the line holds it stays at `reefed_share` or under |
| `release` | Release | `command.guarded` | `held`, `free` | yes | Cuts the mains loose on the water |
| `beacon` | Beacon | `command.switch` | `off`, `on` | no | Goes on by itself in water |
| `outside_pressure` | Air pressure | `measure.pressure`, to 1.1 bar | 1 fitted, 1 to 3 | yes | The height is read from it. A Procedure's step may wait for it |
| `line_pull` | Pull | `measure.force`, to twice the greater rated load of a main | 0, up to 1 | no | |

"Open the drogue", "the drogue was opened". "Open the main parachute", "the main parachute was opened". "Let the parachute go", "the parachute was let go". The parts of a vehicle that are packs are called `chutes` in our reference vehicles.

| Line | Group | Value | Limit |
|---|---|---|---|
| `drogue-pressure`, `main-pressure` | loads and wear | Air pressure when its lines are taut, in the flight of the plan | `drogue_rating`, and `reefed_rating`, or `main_rating` for one that opens at once |
| `drogue-pull`, `main-pull` | loads and wear | Greatest pull on one canopy over its rated load. For a main the greater of the two shares, that while held and that after the cut | 100%. It tears at 1.5 times that, with a spread of 8% (AER-M12) |
| `landing-speed` | loads and wear | `landing_speed` | 12 m/s for a vehicle without a crew (F). With a crew the capsule's line rules (9.4) |
| `afloat` | loads and wear | `floats` | At least `landing_mass`, on a flight that ends at sea |

A parachute is new for every flight: it is packed again for the hours of its entry `canopies`, half of them if nothing tore (10.4).

```toml
[work.build]
canopies = "= 60 h + 2.5 h * canopy_mass / 1 kg + 20 h * mains + 10 h * is_reefed * mains"
floats   = "= 20 h * has_float + 15 h * has_beacon"
assembly = "= 40 h + 8 h * sensor_count"
```

**Drawn:** a cylinder of its mass at 450 kg/m³, a mortar for the drogue, and the canopies while they are out (art direction). **Points:** `base` (`inside`), `riser` (`skin`), from which the vehicle hangs.

## 8.4 Joint

`base.separation`, schema `family.separation/1`, file `packs/base/families/separation/joint.family.toml`. A ring that holds two stages together and lets go once. Physics: STR-M12. What pushes apart, and what sets spinning, are small motors with fixed properties that belong to the joint and need no Study of their own (CAM 2.3).

**Subsystems:** `ring`, `push`, `spin`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `diameter` | Across | 0.20 to 10.00 m, 0.01 m | 1.10 m | all | As the rings it joins |
| `release` | Held by | `bolts`, `clamp-band` | `bolts` | ring | Bolts that burst hold six times as much. A band weighs less than half |
| `push` | Pushed apart by | `none`, `springs`, `small-motors` | `springs` | push | Springs are simple and weak. Motors push hard and leave smoke on what they push |
| `push_energy` | Springs | `springs` 10 to 20,000 J, else 0 to 0, 10 J | 300 J | push | Parts faster. A kilogram for 60 J |
| `push_impulse` | Motors | `small-motors` 100 to 200,000 N s, else 0 to 0, 100 N s | 1,000 N s | push | The same, a kilogram for 900 N s |
| `spin_impulse` | Spin motors | 0 to 20,000 N s, 10 N s | 0 | spin | Sets the upper stage spinning, so that it keeps its aim without steering. It can't be steered afterward either |

| Change | Holds, kN/m | Parts 400 kg from 900 kg at, m/s | Dry mass, kg | Work, h |
|---|---|---|---|---|
| **Default** | 500 | 1.47 | 26.1 | 113 |
| `clamp-band` | 80 | 1.47 | 14.0 | 113 |
| Push `none` | 500 | 0.00 | 21.1 | 93 |
| Springs of 1,200 J | 500 | 2.94 | 41.1 | 113 |
| `small-motors`, 2,000 N s | 500 | 7.22 | 23.4 | 153 |
| Spin motors, 1,000 N s | 500 | 1.47 | 27.2 | 153 |
| Diameter 1.90 m | 500 | 1.47 | 41.2 | 137 |

| Figure | Formula |
|---|---|
| `load_held` | 500 kN/m for bolts, 80 for a band (F) |
| `dry_mass` | `0.4 kg + π D · (6.0 or 2.5 kg/m) + push_energy/60 + 2.5 (push_impulse + spin_impulse)/(230 g0)` (F, the motors by PRP-M14 with one and a half times their powder in cases) |
| `parting_speed` | `sqrt(2E/μ) + J/μ`, with `μ` the product of the two masses over their sum |
| `spin_rate` | `spin_impulse · D/2` over `roll_inertia` (7.4) |

Channel: `part`, shown as "Separate", `command.guarded`, `joined` or `parted`, always on the Console. "Separate the stages", "the stages were separated". Reading: `parted`, `measure.position`, 1 fitted, 0 to 2, shown as "Parted".

| Line | Group | Value | Limit |
|---|---|---|---|
| `line-load` | loads and wear | `line_load` | `load_held` |
| `clear` | loads and wear | Least gap at the rim while the nozzle is still inside the section below (STR-M12) | At least 0 |
| `parts` | loads and wear | Speed apart five seconds after it opens, with the dying push of the stage below (PRP-M7) | At least 0.3 m/s (F) |

```toml
[work.build]
ring     = "= 40 h + 30 h * diameter / 1 m"
push     = "= push_work + 40 h * has_spin"        # none 0 h, springs 20 h, small-motors 60 h
assembly = "= 20 h + 8 h * sensor_count"
```

**Drawn:** a ring 60 mm high, with bolts or a band, and motors at four places outside. **Points:** `lower_ring`, `upper_ring`. The section below an upper stage's engine is an ordinary hull section.

## 8.5 Fairing

`base.fairing`, schema `family.fairing/1`, file `packs/base/families/fairing/fairing.family.toml`. Two halves that keep the air off a payload and are thrown away above it. It opens with the joint, by the same Study. One subsystem, `shell`. Physics: STR-M3, AER-M8, AER-M15.

| Id | Shown as | Range and step | Default | What it is, and its price both ways |
|---|---|---|---|---|
| `diameter` | Across | 0.30 to 12.00 m, 0.01 m | 1.10 m | Room for wider payloads. Mass, drag |
| `base_diameter` | Across at its foot | 0.30 to 12.00 m, 0.01 m | 1.10 m | As the stage below. The two are joined by a cone of 15° |
| `barrel_length` | Straight part | 0 to 25.00 m, 0.01 m | 1.00 m | Room, mass |
| `nose_length` | Nose | 0.30 to 20.00 m, 0.01 m | 1.80 m | A longer nose cuts the air better and stays cooler. Mass |

| Change | Room, m³ | Mass, kg | Work, h |
|---|---|---|---|
| **Default** | 1.52 | 44.2 | 301 |
| Nose 3.00 m long | 1.90 | 59.8 | 362 |
| Barrel 2.50 m | 2.95 | 85.3 | 457 |
| Diameter 1.60 m on a base of 1.10 m | 3.22 | 103.6 | 522 |
| Diameter and base 3.00 m, barrel 4 m, nose 5 m | 40.06 | 573.1 | 1,969 |

`dry_mass = 4.95 A^1.15` with `A` the surface of nose, barrel and cone (STR-M3). `volume = π D²/4 (barrel_length + nose_length/3)`. Channel: `drop`, "Drop the fairing", `command.guarded`, `closed` or `gone`, always on the Console. "Drop the fairing", "the fairing was dropped". Reading: `skin_temp`, `measure.temperature`, to 1,200 K, 0 fitted, up to 2, shown as "Skin".

| Line | Group | Value | Limit |
|---|---|---|---|
| `skin-heat` | heat | Hottest skin of the plan | 420 K |
| `bared` | heat | Heat of the air on the payload when the fairing goes, half of density times the cube of speed | 1,135 W/m², the sunlight it is built for (F) |

```toml
[work.build]
shell    = "= 60 h + 30 h * surface_area / 1 m^2"
assembly = "= 40 h + 8 h * sensor_count"
```

**Points:** `lower_ring`, `inside`. It carries nothing but itself, so it takes no `line_load`, and STR-M3 covers the air on it.

## 8.6 Jets

`base.reaction-control`, schema `family.reaction-control/1`, file `packs/base/families/thrusters/jets.family.toml`. Small rockets that turn a vehicle where there is no air, and push it a little. Physics: PRP-M16, PRP-M17, GNC-M3.

**Subsystems:** `jets`, `tank`, `feed`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `propellant` | Propellant | `cold-nitrogen`, `hydrogen-peroxide`, `hydrazine`, `nto-mmh` | `cold-nitrogen` | all | From simple and weak to strong and hard to handle |
| `layout` | Jets | `spinner` (4), `six`, `twelve`, `sixteen` | `six` | jets | `spinner` keeps a spinning vehicle aimed. `six` turn it, one for each way. `twelve` turn it without pushing. `sixteen` push in every direction too |
| `thrust` | Thrust of one | `cold-nitrogen` 0.05 to 50 N, else 0.50 to 1,000 N, 0.05 N | 10 N | jets | Turns faster. Uses more for each correction, because the shortest pulse is stronger |
| `propellant_mass` | Propellant | 0.1 to 5,000.0 kg, 0.1 kg | 5.0 kg | tank | Lasts longer. Nitrogen needs 1.2 kg of bottle for each kilogram |
| `strings` | Strings | 1 to 2, 1 | 1 | jets, feed | The whole set twice, each with a valve of its own to shut it off. A jet that sticks open is then survivable |

| Change | Specific impulse, s | Impulse aboard, N s | A valve takes, W | Dry mass, kg | With propellant, kg | Work, h |
|---|---|---|---|---|---|---|
| **Default**: nitrogen | 70 | 3,326 | 5.0 | 10.3 | 15.3 | 194 |
| `hydrogen-peroxide` | 159 | 7,564 | 9.6 | 7.5 | 12.5 | 241 |
| `hydrazine` | 223 | 10,616 | 9.6 | 7.6 | 12.6 | 287 |
| `nto-mmh` | 298 | 14,152 | 9.6 | 12.3 | 17.3 | 380 |
| Thrust 50 N each | 70 | 3,326 | 5.0 | 11.0 | 16.0 | 194 |
| `twelve` | 70 | 3,326 | 5.0 | 11.6 | 16.6 | 266 |
| Two strings | 70 | 3,326 | 5.0 | 12.6 | 17.6 | 266 |
| Propellant 20 kg | 70 | 13,302 | 5.0 | 28.3 | 48.3 | 217 |

| Figure | Formula |
|---|---|
| `isp` | PRP-M16, less what pulses and gas cost: nitrogen `76 s · 0.92`, peroxide `171 · 0.93`, hydrazine `240 · 0.93`, `nto-mmh` `342 · 0.87` |
| `count` | Jets of the layout, times `strings` |
| `dry_mass` | `jets + tank + 1.0 strings + 0.09 count (+ 0.3 kg, not nitrogen)`. A jet: nitrogen `0.10 + 0.003 F`, else `0.30 + 0.0085 F`, `nto-mmh` 0.3 more. Tank: nitrogen `299.8 m/250 + 2`, else `3 kg` for each liquid and `71.2 m/(0.75 ρ)`, ρ 1,392, 1,006 and 1,200 kg/m³ (R) |
| `gas_pressure` | When full: 240 bar for nitrogen. For the others 28 bar on a tank three quarters full, which falls to 7 as it empties (F) |
| `impulse` | `0.97 propellant_mass · isp · g0` |
| `turn_power` | `2 F · jet_arm / inertia` (7.4), the turning speed that a second of thrust gives |
| `valve_power` | While a valve is open 5 W for nitrogen, else `9.5 W + 0.006 F` |

| Channel | Shown as | Type | Range, states | Default | Always | Does or reads |
|---|---|---|---|---|---|---|
| `supply` | Supply | `command.switch` | `shut`, `open` | `shut` | yes | The valve between tank and jets |
| `string`, with 2 strings | String in use | `command.switch` | `both`, `first`, `second` | `both` | no | Which set gets propellant. A jet that sticks open is stopped here |
| `gas_pressure` | Gas pressure | `measure.pressure` | to 1.25 times the figure | 1, 1 to 2 | yes | |
| `level` | Level | `measure.level` | to 1 | 1, 1 to 2 | yes | Worked out from pressure and temperature, so its band is wide |
| `push_x`, `push_y`, `push_z`, with `sixteen` | Push ahead, sideways, up | `command.setting` | −1 to 1, 0.01 | 0 | no | For a dance of two vehicles |

"Open the supply of the jets", "the supply of the jets was opened". The attitude is set at the guidance unit (8.2).

| Line | Group | Value | Limit |
|---|---|---|---|
| `jet-left` | propellant | What is left at the end of the plan, by the disturbances of GNC-M4 and the turns of the plan | At least 0 |
| `jet-pulses` | loads and wear | Pulses of the hardest worked jet over the rated number (FLR-M2): 100,000 for nitrogen and `nto-mmh`, 20,000 for peroxide, 200,000 for hydrazine (F) | 100% |

```toml
[work.build]
jets     = "= 12 h * count * propellant_work"                                  # nitrogen 1.0, peroxide 1.3, hydrazine 1.6, nto-mmh 2.2
tank     = "= (60 h + 10 h * sqrt(propellant_mass / 1 kg)) * propellant_work"
assembly = "= 40 h + 8 h * sensor_count"
```

**Drawn:** a round tank, or two, and nozzles in blocks of two or four at equal angles. **Points:** `tank` (`inside`), `blocks` (`skin`).

## 8.7 Solid motor

`base.solid-motor`, schema `family.solid-motor/1`, file `packs/base/families/solid/solid-motor.family.toml`. A case full of rubber that burns from the inside out. It can wait for years, needs no plumbing, and can't be stopped. It is on no path that the player must take, and is the third thing that release 1 would drop (GDD 11.2). Physics: PRP-M14.

**Subsystems:** `case`, `grain`, `nozzle`.

| Id | Shown as | Names, or range and step | Default | Touches | What it is, and its price both ways |
|---|---|---|---|---|---|
| `propellant` | Propellant | `pban`, `htpb` | `pban` | grain | `htpb` gives 1% more, and the new rubber takes a fifth more work (F) |
| `diameter` | Across | 0.10 to 5.00 m, 0.01 m | 0.80 m | all | More propellant |
| `segments` | Pieces of the grain | 1 to 6, 1 | 1 | grain, case | Each piece burns at its ends too. More pieces, more pressure at the start |
| `segment_length` | Length of a piece | 0.20 to 10.00 m, 0.01 m | 1.60 m | grain, case | More propellant and more pressure |
| `bore` | Hole in the middle | 0.05 to 4.00 m, 0.01 m | 0.26 m | grain | Wider: less propellant, a shorter and harder burn. Under 0.3 of the diameter the pressure climbs steeply toward the end |
| `throat_diameter` | Throat | 10 to 1,500 mm, 1 mm | 140 mm | nozzle, grain | Wider: less pressure, a lighter case and a longer burn |
| `area_ratio` | Area ratio | 2.0 to 100.0, 0.1 | 20.0 | nozzle | As for an engine |
| `rated_pressure` | Case holds | 10 to 200 bar, 1 bar | `auto` | case | `auto` is 1.15 times the highest pressure that the burn reaches, warm |

| Change | Propellant, kg | Burns, s | Mean thrust in vacuum, kN | Highest pressure, bar | Specific impulse in vacuum, s | Case and nozzle, kg | Gives 100 kg, m/s | Work, h |
|---|---|---|---|---|---|---|---|---|
| **Default** | 1,194 | 27.9 | 118.7 | 46.9 | 282.8 | 151.5 | 4,850 | 1,039 |
| `htpb` | 1,223 | 29.0 | 118.4 | 46.6 | 286.3 | 155.2 | 4,932 | 1,113 |
| Bore 0.36 m | 1,057 | 21.4 | 136.8 | 52.2 | 282.8 | 142.7 | 4,654 | 1,020 |
| Two segments of 0.80 m | 1,194 | 28.4 | 116.6 | 55.5 | 282.8 | 167.6 | 4,708 | 1,045 |
| Three segments of 1.60 m, throat 260 mm | 3,582 | 30.1 | 330.3 | 37.8 | 282.8 | 406.2 | 5,793 | 1,700 |
| Throat 115 mm | 1,194 | 22.6 | 146.7 | 85.8 | 282.8 | 224.1 | 4,283 | 1,005 |
| Throat 180 mm | 1,194 | 36.6 | 90.5 | 21.6 | 282.8 | 104.8 | 5,329 | 1,118 |
| Area ratio 50 | 1,194 | 27.9 | 125.2 | 46.9 | 298.2 | 151.5 | 5,115 | 1,233 |

Each piece of the grain adds surface, and the throat has to grow with it. Three pieces of 1.60 m over the throat of 140 mm would burn at 254 bar. `auto` finds no case for that and says `no-case-holds`. With a throat of 260 mm they burn at 38 bar. A player may also type a thinner case. Then the Bench builds it, and `case-pressure` says how far past its limit it is.

The burn is that of PRP-M14: every surface but the outside burns at `r = r0 (p/4.31 MPa)^n`, with 9.35 mm/s and 0.35 for `pban`, 9.0 and 0.32 for `htpb`, in steps of 20 ms. The grain is 20 mm narrower than the case. The table takes the pressure that belongs to each surface, without the 0.3 s in which the flame spreads and with a throat that doesn't wear. `dry_mass = 0.135 m_p (0.4 + 0.6 p_rated/60 bar)`, which is STR-M3 at 60 bar (F for other pressures). `length = N L + 0.1 (N−1) + 0.4 D + 1.6 (sqrt(ε)−1) d_t`. Unit differences: burn rate 0.5% (PRE-M2), so two motors never burn alike.

Its figures are `propellant_mass`, `burn_time`, `thrust_vacuum` (the mean), `peak_pressure`, `isp_vacuum`, `dry_mass`, in the order of the table, and `length` and `exit_area`. "Gives 100 kg" isn't in the file.

| Reason | When | What the Bench says |
|---|---|---|
| `no-propellant` | The bore is as wide as the case, less 20 mm | There is no room for propellant around a hole this wide. |
| `no-case-holds` | `auto` needs more than 200 bar | This grain burns at {pressure} bar, and our tables end at 200. |

Channel: `fire`, "Fire the motor", `command.guarded`, `safe` or `lit`, always on the Console. "Fire the motor", "the motor was fired". Readings: `pressure` (`measure.pressure`, to `1.2 rated_pressure`), 1 fitted, 1 to 3, "Motor pressure"; `case_temp` (`measure.temperature`, to 600 K), 0 fitted, up to 2, "Case". The engine frame isn't used: it has `lower_ring` and `upper_ring`, and a gimbal of 8.2 may turn its nozzle.

| Line | Group | Value | Limit |
|---|---|---|---|
| `case-pressure` | loads and wear | Highest pressure of the burn, at the warmest grain of the plan | `rated_pressure` |
| `grain-cold` | heat | Coldest grain since it was cast | At least 278 K, below which a crack is likely (FLR, cold seals) |

It can't be tested and then flown: a firing uses the unit up. So Heritage on it comes from other units of its block, and the Bench says so.

```toml
[work.build]
case     = "= 150 h + 0.35 h * dry_mass / 1 kg"
grain    = "= (200 h + 0.12 h * propellant_mass / 1 kg) * mix_work"       # pban 1.0, htpb 1.2
nozzle   = "= 100 h + 600 h * sqrt(exit_area / 1 m^2)"
assembly = "= 60 h + 8 h * sensor_count"
```

**Drawn:** a cylinder with two domes, a bell, and the star-shaped igniter at its head.
