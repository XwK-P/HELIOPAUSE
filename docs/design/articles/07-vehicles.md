# 07 Vehicles

How Articles are joined into a rocket, a capsule or a probe, and which values, results and lines belong to the whole. The rules of [01](01-articles.md) hold for all of it. The numbers come from [check_families.py](checks/check_families.py).

## 7.1 Twelve families, fourteen kinds of part

The game design document asks for twelve families in Era I (GDD 11.2). Two of them hold two kinds of part. Each kind has a file, a schema and a count of blocks of its own, and both kinds of a family open together.

| Family | Kind of part | Id | Folder in `packs/base/families/` | Section | Open |
|---|---|---|---|---|---|
| Liquid engine | Engine | `base.liquid-engine` | `engine` | [03](03-liquid-engine.md) | first day |
| Tank and structure | Tank | `base.tank` | `tank` | [04](04-tank.md) | first day |
| | Section of the hull | `base.hull-section` | `structure` | 8.1 | first day |
| Guidance and avionics | Guidance unit | `base.guidance` | `guidance` | 8.2 | first day |
| Recovery | Parachute pack | `base.recovery` | `recovery` | 8.3 | first day |
| Instruments | Instrument | `base.instrument` | `instruments` | 9.5 | first day |
| Separation and fairing | Joint | `base.separation` | `separation` | 8.4 | Study |
| | Fairing | `base.fairing` | `fairing` | 8.5 | Study |
| Reaction control | Jets | `base.reaction-control` | `thrusters` | 8.6 | Study |
| Solid motor | Solid motor | `base.solid-motor` | `solid` | 8.7 | Study |
| Power | Power unit | `base.power` | `power` | 9.1 | Study |
| Communications | Radio | `base.communications` | `communications` | 9.2 | Study |
| Probe bus | Bus | `base.probe-bus` | `probe` | 9.3 | Study |
| Capsule and heat shield | Capsule | `base.capsule` | `capsule` | 9.4 | Study |

The Studies, what each needs from the Record, and the problem behind each stand in the campaign document ([CAM 2.3](../campaign/02-era-1-fire.md#23-studies)). A Study's file lists the ids it opens. Two Studies open a technology and not a family. It is a set of names in a choice:

| Technology | Opens these names | Until then |
|---|---|---|
| `radioisotope-generator` | `lead-telluride` and `silicon-germanium` in the choice `generator` of `base.power` | The names aren't on the Bench, and the choice is the fixed line "none" |
| `crew-cabin` | `crew-cabin` in the choice `cabin` of `base.capsule` | The same |

## 7.2 What documents 08 and 09 leave out because it is always the same

Every kind of part follows documents [01](01-articles.md) and [04](04-tank.md). These rules hold for all twelve new kinds and aren't repeated there.

- **Status:** `flown`, except where a name has its own.
- **A value that a choice switches off** has the range 0 to 0 under that name (`by`). The Bench doesn't show a value whose range is a single number. A value with nothing after `by` has one range for all names.
- **`auto`** is named in the table of values. All other numbers are plain.
- **Sensors.** The tables of changes in 08 and 09 are without sensors, and those of whole vehicles (7.8 to 7.10) with all that are fitted at the start. Each adds 0.2 kg and 8 hours (1.8). The 5 W of 1.8 hold for the sensors of an engine and a tank, in flight too. In the kinds here that power is part of the figure `power`.
- **Dry mass** of a draft shows the allowance for growth of 4.5. A finished unit has been weighed.
- **Where a channel works:** every channel of these kinds in `live`, `coast` and `campaign`, because a vehicle drifts for days between two burns.
- **Formulas** use SI units inside, so a mass is in kg, a pressure in Pa, a force in N and a power in W, unless a unit is written. Those marked R are fits of ours through the published masses of real hardware (6.6). Those marked F are first figures. The rest are models of the simulation documents and carry their number.
- **A channel "with" a choice or a number** is in the file with the field `if`, an expression over the block's own values, such as `if = "has_water > 0"` or `if = "radio_power > 0 W"`. Expressions can't read a choice, so `has_water` is a constant that hangs on `ballast`, as in the hours of work. "With `water`" means the first, "over 0 W" the second. A design for which it is false doesn't have the channel: it isn't on the Console, and a Procedure that names it fails its check.
- **Words of a control.** "The {name}" is its "Shown as" in small letters, unless the text gives another. A switch with the states `off` and `on` says "Switch on the {name}" and "the {name} was switched on". One with `shut` and `open` says "Open the {name}" and "the {name} was opened". A section lists only words that are different.
- **Readings with two states** (`measure.state`) are true or false in a Procedure and yes or no on their face. They are contacts and not sensors that measure. So they have no band, no number of sensors, and cost nothing.
- **Rows on the Console.** A row begins with a control. The readings that answer it follow, in the order of the section's table. Where a section gives rows, those hold.
- **What a name is called on the screen** is the name with spaces for its hyphens, unless the table says more. The phrase for a value (1.8) is its "Shown as" with the number or the name after it: "a skin of 2.0 mm", "a push by springs".
- **Work.** `[work.build]` stands in each section, for a part without sensors. `assembly` is 40 hours unless said otherwise, plus 8 for each sensor. The other tables are the same for every kind here, first figures:

```toml
[work.mount]
mount      = "= 10 h + 0.1 h * dry_mass / 1 kg"

[work.firing]
check_out  = "= 8 h + 4 h * sensor_count"

[work.turnaround]
read_data  = "= 2 h * sensor_count"
inspect    = "= 10 h + 0.1 h * dry_mass / 1 kg"

[work.teardown]
open_up    = "= 0.10 * build_hours"

[work.overhaul]
restore    = "= 0.35 * build_hours"
```

The last two (10.3, 10.4) also go into the files of engine and tank. What a kind needs new for each flight is a third entry of `[work.turnaround]`, `refit`: 10.4.

- **Lines** of the Margin Sheet: each section lists those its schema adds. "Close" and "past" are judged as in 1.6. A line whose value doesn't come from a run has no band and says so.
- **Bands** come from the rows of PRE-M2 that a section names: dry mass, drag, strength, burn rate, conductivity of a shield, wear. A figure that no row covers says "no prediction band yet", like the lines that rest on it.

**Who speaks for it, and who flies it.** The radio loop has a position for each kind of trouble, and the seat has six axes that a hand can take one by one. Both are in the Procedures of the first flight ("The positions" and "Who flies"). So a family file has two fields more, first here: `position` for the family, and `axis` for a control. A channel may name a position of its own. A control without `axis` belongs to `systems`. A family without `position` is spoken for by PROPULSION if it stays with the booster at the last separation, and by CABIN if it goes on. For engine and tank the table below adds them to the files of the Stand.

| Kind | `position` | Controls with an `axis` |
|---|---|---|
| Engine | PROPULSION | `engine`: start, shutdown, throttle |
| Tank, hull section | PROPULSION | `sequence`: the water valve |
| Guidance unit | GUIDANCE | `pitch`, `yaw`, `roll`: the setting and the stick of each |
| Jets | GUIDANCE | none |
| Joint, fairing, parachute pack | RECOVERY | `sequence`: every guarded control |
| Solid motor | PROPULSION | `engine`: its firing |
| Capsule | CABIN, and RECOVERY for `shield_temp`, `bag` and every channel whose name begins with `tower_` or `retro_` | `sequence`: the controls among these |
| Power unit, radio, bus, instrument | none | none |

## 7.3 How parts are joined

A vehicle lists its parts under names that the player gives, and says which point of one meets which point of another ([technical design 06, 7.2](../../tech/06-content-and-assets.md#72-drafts-and-blocks)). On the stand there were three kinds of point. A vehicle that flies needs four more.

| Kind of point | Who has it | What meets there | The two fit if |
|---|---|---|---|
| `thrust`, `propellant-line`, `tank` | Engine, tank, stand | As on the stand (5.1). In a vehicle an engine's `mount` meets the `frame` of a hull section | The section has a mount free and carries the engine's thrust |
| `ring` | Both ends of a hull section, a tank, a joint and a solid motor (`lower_ring`, `upper_ring`). The lower end of a fairing. Both ends of a bus and a capsule, where the upper one is called `top` | One flange stands on the other and carries it | The two diameters differ by at most 10 mm |
| `inside` | Hull section, bus, capsule and fairing have the room. Guidance unit, parachute pack, instrument, power unit, radio and jets go in | A box stands in a room | The room is at least as large as all that stands in it: 7.7 |
| `skin` | The wall of a hull section, a bus or a capsule | What a box has outside: jets, an antenna, a boom, cells, the line of a parachute | Always |

- **A tank that flies** has two points more than a tank on a stand: `lower_ring` and `upper_ring`, at the rims of its two domes. Domes reach into the sections above and below. A section between two tanks is therefore at least 1.414 radii long and 50 mm more.
- **One ring carries one part,** with one exception: a fairing and the payload under it stand on the same ring.
- **What a box has outside needs no joint.** Its points of the kind `skin` go to the wall of the section, bus or capsule in which the box stands. The vanes of a guidance unit go to the exits of the engines of its stage.
- **Several engines on one section** meet the points `frame1`, `frame2` and so on. With one engine the point is called `frame`.
- **A joint of the kind `inside` has a `height`,** from the lower end of the room to the middle of the box. It moves the center of mass and nothing else. If it is left out, the box stands in the middle.
- **Wires and pipes** have no points and no file. All parts between two separation joints share one electric line and one set of wires (7.5). Their mass is in the fifth that a guidance unit adds for trays and wires (8.2), and in the share of a bus (9.3).

A whole vehicle file stands in 7.9.

**`[values]`** holds what the player chooses for the vehicle as a whole and what belongs to no part. `vehicle/1` fixes the keys, and an unknown key is refused. There is one:

| Key | Shown as | Range | Step | Default | What it is | Turn it up | Turn it down |
|---|---|---|---|---|---|---|---|
| `wind_allowance` | Wind it is built for | 500 to 6,000 Pa rad | 10 Pa rad | 3,000 Pa rad | Dynamic pressure times the angle at which the air strikes, for which walls and steering are sized (STR-M2). How many days that leaves is counted in 7.9 | Launches in stronger wind. Thicker walls and more mass | Lighter. Waits for calmer days |

## 7.4 What a part is given by its vehicle

A wall can't be sized without knowing what stands on it. So `vehicle/1` works out the figures below and gives them to the parts, and a part's schema says which it takes. A part never names the vehicle. A part alone on the Bench takes the figure in the last column.

| Given | Unit | Taken by | How it is worked out | Alone |
|---|---|---|---|---|
| `line_load` | N/m | Hull section, tank, joint | The largest of three cases at the part's lower end, below | 20 kN/m |
| `thrust_carried` | N | Hull section with engines | Sum of `thrust_vacuum` of its engines | 0 |
| `engine_count`, `engine_thrust`, `engine_pressure`, `engine_throat` | 1, N, bar, m | Guidance unit | Of the engines of its stage: how many, `thrust` and `chamber_pressure` of one, half of its `throat_diameter` | 1, 93.8 kN, 16 bar, 0.120 m |
| `exit_pressure`, `exit_mach` | bar, 1 | Guidance unit | Of the same engines, where the jet leaves (PRP-M2) | 0.777 bar, 2.51 |
| `carried_mass` | kg | Bus | All that stands on it and in it | 60 kg |
| `boxed_mass` | kg | Bus | What of it is electronics: a radio without its antenna, the control boxes of a power unit | 10 kg |
| `mass_above`, `mass_below` | kg | Joint | The two sides when it opens: what is above it full, what is below it with a tenth of its peroxide left and no other propellant | 400 kg, 900 kg |
| `landing_mass` | kg | Parachute pack | What is left between its joints when all propellant, retro motors and ballast are gone, up to the next whole kilogram, so that the passes of `settle` end | 700 kg |
| `own_drag` | m² | Parachute pack | Drag area of what hangs on it: 1.05 of its base for a capsule, 0.3 of its cross-section for a rocket that hangs by its nose (AER-M8, M9) | 1.0 m² |
| `tight_volume` | m³ | Parachute pack | `volume` of the capsules that land with it. Hull sections let water in, and the vents of empty tanks stand open, so the sheet counts neither (F) | 0 |
| `carried_power` | W | Bus | What everything in it and on it draws, less what a sender sends out | 30 W |
| `inertia`, `jet_arm` | kg m², m | Jets | The largest of the three moments of what the jets turn (STR-M4), and how far from its center of mass they stand | 600 kg m², 0.55 m |
| `roll_inertia` | kg m² | Joint | The moment of its upper side about the long axis | 60 kg m² |
| `spins` | yes or no | Power unit | Whether the bus it stands in has `pointing` `spin`. Without a bus it does | yes |

**The three cases,** at the lower end of a part of radius $R$ that carries the mass $m$ of everything above it and half of its own dry mass (STR-M2):

$$N=\max\left[\frac{n_0\,m\,g_0}{2\pi R},\quad\frac{\max(1.25,n_0)\,m\,g_0}{2\pi R}+\frac{M}{\pi R^2},\quad\frac{n_b\,m_b\,g_0}{2\pi R}\right],\qquad M=2\,(q\alpha)\,S\,\ell\,\xi(1-\xi)^2$$

$n_0$ is thrust at liftoff over weight, and $n_b$ the thrust in vacuum over the weight when its first tank is empty or its peroxide is gone, whatever the plan says, with $m_b$ the masses above at that time. What is left of the propellants then counts as the same share of each (F). $q\alpha$ is `wind_allowance`, $S$ the largest cross-section, $\ell$ the length of the vehicle and $\xi$ the distance from the tip over that length. For an upper stage $n_0$ is the acceleration of the stage below at its burnout.

- **`auto` walls follow the vehicle,** and always end at the same ones. `settle` of a vehicle starts with every `auto` wall of its drafts at its thinnest step, and with the figures of the column "Alone". Each pass takes the masses that the last pass left, works out `line_load` for every part, and lets a wall grow to the thinnest step that holds it. A wall never gets thinner again. It stops after a pass that changed nothing. So neither the order of the parts nor the walls of an older draft matter. If 20 passes aren't enough (F), it says `walls-never-settle` and names the part whose wall still grows, and nothing can be built. In the script two are enough for the walls, and three for the mass of a parachute pack, which is sewn for what hangs on it (8.3). The `auto` of a bus (9.3) grows in the same passes.
- **A tank in a vehicle** has a barrel that also carries `line_load`, and its gas helps. `load_held` is $[N_{skin}+(p-p_a)R/2]/1.4$: $N_{skin}$ is what the bare skin takes before it buckles or yields, as for a section of the hull (8.1), $p$ half a bar below the relief pressure and $p_a$ the 25 kPa outside of STR-M2.
- **What a part was sized for is part of its block,** beside its values. A part that is already a block keeps its walls. A guidance unit keeps the vanes or hinges of the engines it was made for, a parachute pack the mass and the drag that it was sewn for, and so both keep their mass and their hours. What a unit costs to build then depends on its block alone. The same guidance unit under other engines is another block, and so is the same pack on a heavier capsule. If the vehicle asks more of it than it was sized for, a line of that part, such as `line-load` or `main-pull`, is past its limit, and the vehicle can still be built (2.5).
- **Changing `wind_allowance` changes every `auto` wall it reaches,** so it makes new blocks of those parts, as any other value would.

## 7.5 Stages, electricity and orders

- **A stage** is what lies between two separation joints, or below the first or above the last. It isn't a part and has no file. In Era I nothing is joined at the side. Lines and solved results call the stages `stage1`, `stage2` and so on, from the bottom. A vehicle without a joint is one stage, `stage1`.
- **The order in which stages burn** is from the bottom up. It is written in the flight's Procedure, not in the vehicle. The sheet assumes that each stage burns until its first tank is empty or its peroxide is gone, unless the plan says otherwise.
- **Electricity.** Every battery, cell and generator of a stage feeds the same line, and every part of the stage draws from it (THP-M11). While a joint is closed, the lines on its two sides are one.
- **One unit steers.** Where a stack has more than one guidance unit (8.2), the highest one whose gyros run leads. Its three settings hold the whole stack, and it moves the vanes, rudders, gimbals and jets of every stage on its wires. The others lend it what they sense and what their programs can wait for. When a joint opens, each side has a leader of its own, or none. A hand on the stick needn't know which of all this is turning it.
- **Where it is, and how fast.** The readings of `nav`, such as height, speed and air pressure, belong to no part. They are what the agency makes of all sensors, aboard and on the ground (GNC-M14, and the Procedures of the first flight). A step that a vehicle carries out alone can wait only for what is measured aboard (8.2).
- **Orders and readings.** A part can be ordered, by a hand or a Procedure, only as long as an order can reach it: through a wire on the pad until liftoff, through the radio of a guidance unit or of `base.communications` after it, or from a cockpit aboard. A guidance unit with a program carries the Procedure with it, and its program decides which steps it can carry out alone (8.2). Without any of these the vehicle goes on doing what it last did.
- **What a Console shows** is generated from the channels of all parts of the vehicle (Procedures 5.4). A part that has left takes its channels with it.

## 7.6 The sheet of a vehicle

A vehicle has one Margin Sheet (1.6): the lines of its parts, and these of `vehicle/1`. "Named" says whether the head of the sheet may name the line as the closest limit.

| Id | Group | Value | Limit | Named |
|---|---|---|---|---|
| `liftoff-mass` | mass | Everything at the moment of liftoff | What the pad carries (7.7) | yes |
| `liftoff-push` | mass | Thrust at sea level, less what vanes take from it (8.2), over weight | At least 1.15. Below that the rocket clears its tower too slowly to steer (F) | yes |
| `speed-gained` | propellant | For each stage with an engine, the rocket equation, from ignition until its first tank is empty or its peroxide is gone, less the share of thrust that vanes take. Specific impulse in flight: for the first stage a third of the way from sea level to vacuum (F), for the others that in vacuum | none: "what your path asks of it stands on the planner" | no |
| `left` | propellant | For each tank, what remains when the stage stops | At least 0 | yes |
| `battery` | power | For each stage: what its parts draw from two minutes before the liftoff to the end of the plan, over nine tenths of what its batteries hold | 100% | yes |
| `power-later` | power | For a vehicle with generators: what is made, less what has to be made, a tenth being lost on the way, at the early edge, the middle and the late edge of the crossing band (7.10). For one with cells: the same in the worst sunlight of the plan | At least 0 | yes |
| `air-pressure` | loads and wear | The greatest dynamic pressure of the plan | none | no |
| `wind` | loads and wear | Dynamic pressure times angle, for the wind of the day's forecast (AER-M5) | `wind_allowance` | yes |
| `steering` | loads and wear | Side force needed to hold the vehicle straight in the wind it is built for, over what its vanes, gimbals, rudders or jets give, at its worst while an engine burns and the air presses with over 10 kPa. The formula is below | 100% | yes |
| `stability` | loads and wear | Center of pressure behind the center of mass, in diameters, at its least on the way up while the air presses with over 10 kPa (AER-M8) | At least 0 without steering. None while something steers | yes, without steering |
| `crew-load` | loads and wear | The worst ratio of CRW-M12 over the plan, with a crew aboard | 100% | yes |

- **The probe's three figures** are what the campaign document asks for (CAM 6.5). The three years come from the planner's crossing band and move with it.
- **Where the masses sit,** for `stability` and `steering`: each part at the middle of its length, a tank with what the engine has left in it by then, a box at its `height`, engine and vanes with the section that carries them, the escape tower with its capsule. The length of a vehicle is that of its hull sections, barrels, buses, capsules, fairings and solid motors. The 60 mm of a joint (8.4) and the tower aren't counted.
- **Side force needed,** `F = |qα S C_N (x_p − x_m)/(ℓ − x_m)|`, with `qα` the `wind_allowance` at every moment, as if each moment were the windiest, `C_N` the slope of the normal force and `x_p` the center of pressure by AER-M8, both for the Mach number of that moment and the cross-section `S` of the hull at its fins (at its widest without fins), `x_m` the center of mass and `ℓ` the length, all from the tip. It acts at the lower end, where the vanes are, and rudders count as if they sat there too. Vanes count as new. `stability` is `(x_p − x_m)` over the diameter of the same cross-section.
- **The outline for AER-M8** is what is on the vehicle at that moment, from the tip down: each cylinder and each cone is a segment, and a flat front, like the lid of a capsule, is one without length. A capsule is its neck, its cone and a cylinder as high as the cap of its shield is deep (9.4). The flow across the body, which AER-M8 adds at large angles, isn't counted, and neither is the tower. A vehicle that never meets such air on its way has neither of the two lines, and one that nothing steers has only `stability`.
- **A line that needs a path,** such as `air-pressure`, comes from a flight of the plan that the calculation makes with a point mass in the middle of all bands. Without a plan it is absent.
- **For `wind` it flies through the wind of the forecast,** because a rocket drifts along with the air. Its nose points where the plan wants it, and the push of the air from the side is that of AER-M8. The mean wind of January and no drift would give the hop 2,950 Pa rad, and with the drift it is 1,200.
- **Numbers of the head:** liftoff mass, length, thrust over weight, and the speed gained by each stage.

## 7.7 What keeps a vehicle from standing on the pad

As on the stand (5.1), each part can be built, with one exception in the table and one below it. What is refused is the Commit that puts the vehicle together.

| Reason | When | What the Bench says |
|---|---|---|
| `rings-differ` | Two rings that meet differ by more than 10 mm | The {part} is {d1} m wide and the {part} below it {d2} m. |
| `does-not-fit-inside` | The boxes in a room need more than 70% of it (F) | The {room} has {volume} m³, and what stands in it needs {needed} m³. |
| `no-skin-left` | Cells on the `body` (9.1) cover more than the side of what carries them | These cells take {area} m², and the side of the {part} has {skin} m². |
| `dome-in-the-way` | A section between two tanks is shorter than their domes | The domes of the two tanks reach {length} m into this section. |
| `wrong-propellant` | An inlet of an engine has no tank, or one that holds something else | As on the stand |
| `walls-never-settle` | The walls on `auto` still grow after 20 passes (7.4). It refuses the building of these parts too | The wall of the {part} needs more with every try, because each one weighs more. |
| `no-mount` | A section has fewer mounts than engines | This section has {mounts} mounts for {engines} engines. |
| `loose-part` | A part hangs on nothing | The {part} isn't joined to anything. |
| `too-heavy`, `too-tall`, `too-wide` | The pad takes less. The first one takes 35 t, 20 m, and a hull 2.5 m across without its fins (F). The Sites document has the last word | This pad takes {limit}. |

**A part has to fit into a bay.** In a campaign, from release 1 on, a part can't be ordered while no bay takes it, open or being built (SIT 5.4): "This {part} is {length} m long and {width} m across. Our bays take 20 by 2.5 m and 45 by 4 m." The sentence names every bay. What is compared is the length of the part and its greatest width, without fins. The draft and its figures stay as they are, and outside a campaign nothing is refused.

**Room.** A box needs this much, in m³ (F): a guidance unit its mass over 500 kg/m³, a parachute pack its mass over 450, an instrument its mass over 400, a power unit its battery over 1,000, jets their tank. Water comes off the room before anything else. So do the electronics boxes of a bus, and radio and control box stand in those (9.3). Generators sit outside. A capsule with a cabin leaves 54% of its volume as room.

A frame that is too weak for its engines isn't on this list. The line `frame-load` says so (8.1), and the player may build it.

## 7.8 The sounding rocket, `base.sounding-rocket`

The first vehicle that flies (CAM 2.4, rung 4). It needs only the five families of the first day. Its engine is the supplied one, and its tanks have the shape of the stand's.

| Part | Dry, kg | What it holds, kg |
|---|---|---|
| `engine` | 238.3 | 49 |
| `tail` | 85.0 |  |
| `oxygen` | 71.7 | 1,723 |
| `middle` | 24.0 |  |
| `alcohol` | 78.4 | 1,332 |
| `ring` | 49.6 | 650 |
| `nose` | 48.4 |  |
| `guidance` | 71.9 |  |
| `chutes` | 43.5 |  |
| `instrument` | 1.7 |  |

It lifts off with 4,468 kg, is 7.79 m long and 1.10 m wide, and pushes 2.09 times its weight. Values that aren't defaults:

| Part | Block | Values |
|---|---|---|
| `engine` | `base.stand-engine` | block 1 of the campaign |
| `tail` | `base.sounding-tail` | `length` 1.30 m, `engines` `one`, `frame_thrust` 120 kN, `fins` `four`, `fin_span` 0.60 m, `fin_root` 1.00 m, `fin_tip` 0.60 m |
| `oxygen` | `base.sounding-oxygen-tank` | The supplied oxygen tank with `line_length` 0.5 m and `pressurization` `bottled-helium` |
| `middle` | `base.sounding-middle` | the defaults of 8.1 |
| `alcohol` | `base.sounding-alcohol-tank` | The supplied alcohol tank with `line_length` 2.3 m and `bottled-helium` |
| `ring` | `base.sounding-ring` | `length` 0.95 m, `ballast` `water`, `ballast_mass` 650 kg |
| `nose` | `base.sounding-nose` | `length` 2.40 m, `upper_diameter` 0, `material` `steel-304l`, `skin` 0.8 mm. Everything in it stands at a `height` of 0.72 m |
| `guidance`, `chutes` | `base.sounding-guidance`, `base.sounding-chutes` | The defaults of 8.2 and 8.3, but `steering_angle` 15° |
| `instrument` | `base.pressure-gauge` | `pressure-gauge` of 9.5 |

**What it does,** flown straight up with full tanks, in still air. The path is a point mass with the drag of AER-M8, and the vanes take 2.5% of the thrust (8.2).

| | |
|---|---|
| Greatest air pressure | 67 kPa, 40 s after liftoff at Mach 2.0 |
| Engine stops | After 67.8 s, 40.7 km up, at 1,773 m/s and 8.1 g |
| Peak | 207 km |
| Nose skin, a meter behind the tip | 494 K. Aluminum of 1.6 mm would pass its 420 K |
| Steering in the design wind | At most 90% of what the vanes give, 32 s after liftoff at Mach 1.4: 0.103 of the thrust, from a pair of vanes that gives 0.114 |
| Coming down with the water gone | 10 g, then 42 m/s at 5 km. There the drogue opens, at 664 Pa |
| The main parachute | Opens at 3 km and 972 Pa, is held for 8 s, and pulls with 20 kN at most |
| Landing in the sea | 713 kg at 8.3 m/s |

**Why there is water in its nose.** This engine is strong for so small a rocket, and three things follow. The player can find each of them on the Bench.

1. Without the water the rocket climbs to 535 km, and as its tanks run empty the engine makes it tail-heavy. From Mach 2.1 on, 35 s after liftoff, only the vanes hold it, and its stability falls to -1.5 diameters.
2. The water keeps the nose ahead for longer, until Mach 3.3, 53 s after liftoff. From there on the vanes have little to do, because stability never falls under -0.4 diameters. At the greatest air pressure the water is worth 0.7 of a diameter.
3. At the top the water has to go. With it, the rocket falls nose first like a dart, and passes 5 km at 1,127 m/s, where no parachute opens. Without it, the center of mass lies behind the middle of the outline, and the rocket falls flat across the wind, slow enough for a parachute.

So the reference Procedure opens the water valve 10 seconds after the engine stops. The water leaves as a cloud of ice in sunlight, 60 to 200 km up. Real rockets have done this: in 1962 two Saturn I flights let go of their water ballast at 105 and 167 km (6.6). Forgetting the valve is an honest way to lose a rocket, and the trace says why.

**What single changes do.** The whole rocket is sized anew each time.

| Change | Liftoff, kg | Peak, km | Stability at the greatest air pressure, diameters | Steering used, at its worst | Air pressure when the engine stops, kPa |
|---|---|---|---|---|---|
| **Reference** | 4,468 | 207 | 0.59 | 90% | 5.7 |
| Water 400 kg | 4,210 | 284 | 0.35 | 81% | 3.5 |
| No water | 3,795 | 535 | -0.11 | 65% | 1.4 |
| Both barrels half a meter longer | 5,426 | 127 | 0.94 | 92% | 7.8 |
| The same, with peroxide for 105 s | 5,446 | 283 | 0.92 | 91% | 1.0 |
| Larger fins, 0.80 by 1.30 by 0.80 m | 4,481 | 203 | 1.08 | 171% | 5.9 |
| Engine cut at 1,300 m/s | 4,468 | 115 | 0.59 | 90% | 19.1 |

- **Longer tanks climb lower,** because the engine has peroxide for 75 s, and the turbine stops with 604 kg of propellant left. The line `turbine-gas` says so before the build. With peroxide for 105 s the player gets a new block of the engine, and a rocket that climbs higher than the reference. This is the design lesson of the campaign's minutes 75 to 95 (CAM 2.5).
- **Larger fins ask more of the vanes than they have.** The wind turns such a rocket into itself, and holding it upright takes more side force than it has. That is worst near Mach 1.4, where fins lift most.
- **Faster than Mach 3.3 the fins lose their hold.** Their lift fades with speed and that of the nose doesn't, so only the vanes keep the rocket straight. That is why its sheet shows a stability under 0.
- **After the engine stops nothing steers.** Under 10 kPa a tumble breaks nothing (F). This rocket falls flat through 6 kPa later on in any case. After the early cutoff in the last row nothing steers it at nearly 20 kPa, and there a tumble may break it.

| Foot of | Carries, kg | Line load, kN/m | Holds, kN/m | Skin, mm |
|---|---|---|---|---|
| `tail` | 4,067 | 28.3 | 56 | 1.6 |
| `oxygen` | 2,272 | 23.1 | 98 | 1.6 |
| `middle` | 2,248 | 22.0 | 56 | 1.6 |
| `alcohol` | 837 | 20.7 | 94 | 1.6 |
| `ring` | 138 | 11.5 | 56 | 1.6 |
| `nose` | 0 | 7.3 | 27 | 0.8 |

**The sheets of the two reference rockets,** for the plans of 7.8 and 7.9. Stability and steering are each at their worst (7.6), so they belong to different moments. `wind` and `crew-load` have no number here, because the first hangs on the day and the second on each second of the flight.

| Line | Limit | `base.sounding-rocket` | `base.first-hop` |
|---|---|---|---|
| `liftoff-mass` | 35,000 kg | 4,468 kg | 25,808 kg |
| `liftoff-push` | at least 1.15 | 2.09 | 1.36 |
| `speed-gained`, first stage | none | 2,521 m/s | 4,643 m/s |
| `left`, oxygen | at least 0 | 0 kg | 2,023 kg |
| `left`, alcohol | at least 0 | 7 kg | 1,565 kg |
| `battery`, first stage | 100% | 42% | 8% |
| `battery`, capsule | 100% |  | 5% |
| `air-pressure` | none | 66.9 kPa | 35.7 kPa |
| `steering` | 100% | 90% | 73% |
| `stability` | none, it steers | -0.39 | -1.48 |
| `tail.frame-load` | the frame | 112.1 of 120 kN | 403.1 of 420 kN |
| `chutes.main-pressure` | `reefed_rating` | 972 of 1,500 Pa | 893 of 4,000 Pa |
| `chutes.main-pull` | 100% | 85% | 77% |
| `chutes.afloat` | at least what lands | 769 for 713 kg | 2,999 for 900 kg |
| `capsule.escape` | `escape_thrust` |  | 130 of 231 kN |

## 7.9 The suborbital booster and capsule, `base.first-hop`

The slice's vehicle (GDD 12; CAM 2.4, rungs 6 and 13). Its answer key is Mercury-Redstone 3.

| Part | Dry, kg | What it holds, kg |
|---|---|---|
| `engine` | 627.9 | 461 |
| `tail` | 273.0 |  |
| `oxygen` | 333.4 | 12,556 |
| `middle` | 73.3 |  |
| `alcohol` | 359.7 | 9,668 |
| `neck` | 106.4 |  |
| `booster_guidance` | 117.5 |  |
| `joint` | 20.5 |  |
| `capsule` | 774.7 |  |
| escape tower, part of `capsule` | 295.6 |  |
| `jets` | 13.0 | 15 |
| `guidance` | 49.4 |  |
| `chutes` | 54.2 |  |
| `horizon` | 5.8 |  |
| `pressure` | 1.7 |  |
| `skin` | 1.2 |  |

| | `base.first-hop` | Mercury-Redstone 3 |
|---|---|---|
| Liftoff mass | 25,808 kg | 29,982 kg |
| Booster, empty | 1,912 kg | 3,717 kg |
| Capsule at separation, and its escape tower | 915 kg and 296 kg | 1,295 kg, and about 495 kg |
| Thrust at sea level | 347 kN | 351 kN |

It is 15.16 m long without its tower.

Our booster is lighter for a reason that the simulation documents know: the Redstone was built as a field missile and weighs 1.93 times what STR-M2 computes (STR-M3). Our capsule carries smaller batteries, one set of jets in place of two, no retro motors, which GDD 12.3 doesn't list and a hop doesn't need, and no ballast in its tower.

| Part | Block | Values that aren't defaults |
|---|---|---|
| `engine` | `base.hop-engine` | `chamber_pressure` 22 bar, `throat_diameter` 383 mm, `area_ratio` 4.80, `peroxide_time` 140 s, `wall_thickness` 2.0 mm, `coolant_speed` 20 m/s, `film_cooling` 0.12, `pump_inlet_pressure` 1.90 bar |
| `tail` | `base.hop-tail` | `length` 1.90 m, both diameters 1.78 m, `engines` `one`, `frame_thrust` 420 kN, `fins` `four`, `fin_span` 0.75 m, `fin_root` 1.40 m, `fin_tip` 0.70 m, `rudders` `fitted` |
| `oxygen` | `base.hop-oxygen-tank` | `diameter` 1.78 m, `barrel_length` 3.72 m, `relief_pressure` 3.0 bar, `outlet_diameter` 170 mm, `line_length` 0.5 m, `bottled-helium` |
| `middle` | `base.hop-middle` | `length` 1.35 m, both diameters 1.78 m |
| `alcohol` | `base.hop-alcohol-tank` | `diameter` 1.78 m, `barrel_length` 3.84 m, `relief_pressure` 2.8 bar, `outlet_diameter` 160 mm, `line_length` 5.4 m, `bottled-helium` |
| `neck` | `base.hop-neck` | `length` 2.00 m, `lower_diameter` 1.78 m, `upper_diameter` 1.90 m |
| `booster_guidance`, in `neck` | `base.hop-booster-guidance` | `platform`, `speed-cutoff`, `vane_area` 0.060 m², `battery_energy` 600 Wh |
| `joint` | `base.hop-joint` | `diameter` 1.90 m, `clamp-band`, `small-motors` with 4,500 N s |
| `capsule` | `base.hop-capsule` | `cabin` `crew-cabin` with the defaults of 9.4, `retro_pack` `none` |
| `guidance`, in `capsule` | `base.hop-guidance` | `free-gyros`, `clock`, steering `none`, `battery_energy` 3,000 Wh |
| `jets`, on `capsule` | `base.hop-jets` | `propellant` `hydrogen-peroxide`, `layout` `twelve`, `thrust` 25 N, `propellant_mass` 15 kg |
| `chutes`, in `capsule` | `base.hop-chutes` | `main_diameter` 19.2 m, `reefed_time` 4.0 s, `reefed_rating` 4.00 kPa, `main_rating` 1.00 kPa, `drogue_rating` 8.00 kPa, `float_volume` 0. The capsule floats by itself |
| `horizon`, `pressure`, `skin`, in `capsule` | `base.horizon-scanner`, `base.pressure-gauge`, `base.temperature-panel` | `type` as their names, `copies` 2 for the first |

**What it does.** Flown by the simulation team's program for the real flight, with our masses and engine. The program's angle, and the speed at which the engine stops, are set so that peak and distance are those of 5 May 1961. Everything else is a result.

|  | Ours | Mercury-Redstone 3 |
|---|---|---|
| Liftoff, thrust over weight | 1.36 | 1.19 |
| Greatest air pressure | 35.7 kPa at 63 s | 28.1 kPa at 84 s |
| Engine stops | 118 s, 57.8 km up, 2,257 m/s | 142 s, 2,252 m/s |
| Greatest load going up | 6.0 g | 6.2 g |
| Peak | 187.5 km, set | 187.5 km |
| Distance | 487 km, set | 487 km |
| Greatest load coming down | 10.7 g | 11.0 g |
| Splashdown | 975 s, at 8.3 m/s | 922 s, about 9.1 m/s |

| Foot of | Carries, kg | Line load, kN/m | Holds, kN/m | Skin, mm |
|---|---|---|---|---|
| `tail` | 24,417 | 61.8 | 67 | 2.3 |
| `oxygen` | 11,527 | 46.1 | 99 | 1.6 |
| `middle` | 11,454 | 41.6 | 42 | 1.9 |
| `alcohol` | 1,426 | 35.5 | 93 | 1.6 |
| `neck` | 1,210 | 29.1 | 33 | 1.8 |

- **The engine stops with 22 seconds of propellant left,** 3.6 tonnes. A heavier capsule or a headwind may use them.
- **Its steering has room.** The wind it is built for asks most of it 94 s after liftoff at Mach 3.5: 0.028 of the thrust at sea level in side force. A pair of vanes gives 0.034, and the rudders 0.004 in the thin air up there. At the greatest air pressure its stability is 0.45 diameters. The capsule's wide front makes it turn away from the wind when it is fast.
- **The rudders** give nothing above the air. That is the first boundary as the hand feels it (GDD 6.1).
- **The drogue is larger than the real one,** 4.0 m in place of 1.8, for a gentler opening. It opens at 3.2 kPa. Behind it the main parachute opens at 0.89 kPa, and behind the real one it opened at about 2.5 (AER-M12).
- **The main parachute is held for 4 s and not for 8,** because after an abort from the pad it opens about 300 m up (Procedures 8.8). If its lines are taut at 5 m/s (F), its pull has settled 125 m lower. Held for 8 s it would need 292 m. The price is a harder pull, up to 39 kN.
- **Both parachutes are sewn for more than the plan asks,** because the texts of the Procedures let the drogue open at up to 8 kPa and the main at up to 4, after an abort for example (Procedures 8.5). At those pressures neither pulls harder than its rated load.
- **With 3,000 Wh its capsule runs for 6.1 hours.** So electricity is not what limits this flight, and it needs neither the power family nor the communications family (CAM 2.10).

**On how many days the wind lets them fly.** Counted by the script for both rockets of 7.8 and 7.9: 300 days for each month at Cape Canaveral, with the mean and the spread of the measured winds and one gust a day (AER-M5).

| Month | Hop: the mean wind asks, Pa rad | Days under 2,000 | Days under 3,000 | Sounding rocket: the mean wind asks, Pa rad | Days under 2,000 | Days under 3,000 |
|---|---|---|---|---|---|---|
| January | 1,200 | 76% | 100% | 890 | 86% | 100% |
| April | 1,060 | 90% | 100% | 850 | 95% | 100% |
| July | 390 | 100% | 100% | 350 | 100% | 100% |
| October | 750 | 98% | 100% | 570 | 97% | 100% |

- **In the worst month** the hop can fly on 99% of the days and the sounding rocket on 99%. Built for 2,000 Pa rad it would be about 76% and 86%. The rest are winter days with a strong wind from the west, 6 to 11 km up. Clouds, lightning and the wind at the pad take other days (AER-M6).
- **How hard the air pushes from the side decides much of it,** because that carries the rocket along with the wind. AER-M8 gives the hop 4.0 per radian when it is slow and 6.0 at Mach 1.4. The simulation team's program for the real flight takes 3.0 at every speed, and flown with it the worst month leaves the hop 94% at 3,000 Pa rad. The count leaves out the side force of the vanes. A separate run that has it finds 3 or 4 more days in a thousand too windy at 3,000.
- **The hop pays nothing for it.** The end of the burn asks for thicker walls than the wind does, so mass and peak are the same at 2,000 and at 3,000. Only its steering has more to do.
- **The sounding rocket pays with its vanes.** They turn 15° and not 10, which weighs 2 kg.

**The whole file.** Every point that has to meet another is in it.

```toml
# packs/base/reference/first-hop/first-hop.vehicle.toml
schema = "vehicle/1"
id     = "base.first-hop"
joints = [
  { from = "engine.mount",          to = "tail.frame" },
  { from = "oxygen.lower_ring",     to = "tail.upper_ring" },
  { from = "middle.lower_ring",     to = "oxygen.upper_ring" },
  { from = "alcohol.lower_ring",    to = "middle.upper_ring" },
  { from = "neck.lower_ring",       to = "alcohol.upper_ring" },
  { from = "joint.lower_ring",      to = "neck.upper_ring" },
  { from = "capsule.lower_ring",    to = "joint.upper_ring" },
  { from = "oxygen.outlet",         to = "engine.oxygen_inlet" },
  { from = "alcohol.outlet",        to = "engine.fuel_inlet" },
  { from = "booster_guidance.base", to = "neck.inside" },
  { from = "guidance.base",         to = "capsule.inside" },
  { from = "chutes.base",           to = "capsule.inside", height = "2.00 m" },
  { from = "jets.tank",             to = "capsule.inside" },
  { from = "horizon.base",          to = "capsule.inside" },
  { from = "pressure.base",         to = "capsule.inside" },
  { from = "skin.base",             to = "capsule.inside" },
]

[values]
wind_allowance = "3000 Pa*rad"

[parts]
alcohol          = "base.hop-alcohol-tank"
booster_guidance = "base.hop-booster-guidance"
capsule          = "base.hop-capsule"
chutes           = "base.hop-chutes"
engine           = "base.hop-engine"
guidance         = "base.hop-guidance"
horizon          = "base.horizon-scanner"
jets             = "base.hop-jets"
joint            = "base.hop-joint"
middle           = "base.hop-middle"
neck             = "base.hop-neck"
oxygen           = "base.hop-oxygen-tank"
pressure         = "base.pressure-gauge"
skin             = "base.temperature-panel"
tail             = "base.hop-tail"
```

The other reference vehicles are written the same way: the parts of their tables from the bottom up, ring on ring, and every box in the section, bus or capsule that its row names. The sounding rocket stands in `packs/base/reference/sounding-rocket`.

**Its engine is a larger one of the same family as the Stand's,** and the player has fired it on a stand before a crew flies on it. Puyang decided this on 29 December 2026. GDD 12.3 says so. The supplied engine would lift this capsule too, but hardly into space:

| Peroxide for | Liftoff, thrust over weight | Peak with walls as our formulas give them, km | Peak with walls 1.93 times as heavy, km |
|---|---|---|---|
| 118 s | 1.33 and 1.26 | 118 | 85 |
| 133 s | 1.20 and 1.14 | 138 | 96 |
| 143 s | 1.13 and 1.08 | 149 | 100 |

The Redstone's walls weigh 1.93 times what STR-M2 computes (STR-M3), so the last column is the likely one. Space begins at 100 km. The best of that column just misses it with 99.9 km, and leaves the pad with 1.08 times its weight, where `liftoff-push` asks for 1.15.

**The stand it needs** is that of 5.3 with three larger values, and everything else as it is there. Engine and tanks fit. In the campaign it is the first stand after it has grown (CAM 2.7). In a game without a campaign it is a Site of its own, `base.large-stand`, in `packs/base/sites/large-stand/large-stand.site.toml`.

| Value | The first stand | This one |
|---|---|---|
| `thrust` | 250 kN | 400 kN |
| `deluge_flow` | 180 kg/s | 670 kg/s, as much as the first one gives for each kilonewton of its engine (F) |
| `gas_flow` | 0.3 kg/s | 0.6 kg/s (F) |

The hour that GDD 12.3 gives a newcomer is that of the flight, from cold panel to splashdown. This firing comes before it and isn't counted.

## 7.10 The reference probe, `base.longshot`

The probe of [CAM 2.9](../campaign/02-era-1-fire.md#29-the-long-shot), the smallest that works in the [simulation team's study](../../simulation/missions/escape-probe.md#6-the-players-probe).

| Part | Dry, kg | What it holds, kg |
|---|---|---|
| `bus` | 97.8 |  |
| `power` | 67.4 |  |
| `radio` | 34.9 |  |
| `jets` | 11.5 | 25 |
| `plasma` | 3.2 |  |
| `ions` | 3.5 |  |
| `cosmic_rays` | 3.4 |  |
| `waves` | 1.6 |  |
| `glow` | 0.9 |  |
| `field` | 5.8 |  |

It weighs 255 kg with 25 kg of hydrazine, against the 260 kg for which the campaign document sizes the launcher.

The blocks are called `base.longshot-` and the name of the part, such as `base.longshot-bus`. `power`, `radio`, `jets` and the instruments stand in the bus.

| Part | Values that aren't defaults |
|---|---|
| `bus` | `spin_rate` 5.0, `diameter` 1.40 m, `height` 0.35 m, `box_volume` 45 L, `box_wall` 11.0 mm, `tolerant`, `blankets-shutters`, `spares` `cold`. `rated_mass` settles at 255 kg |
| `power` | `generator` `silicon-germanium`, `generators` 1, `cells` and `battery` `none`, `rated_power` 160 W |
| `radio` | `2300-mhz`, `transmit_power` 8 W, `dish_diameter` 2.74 m, `carrier_share` 0.25, `slowest_rate` 2 bit/s, `convolutional`, `transponder` `fitted`, `spares` `cold` |
| `jets` | `propellant` `hydrazine`, `layout` `spinner`, `thrust` 5 N, `propellant_mass` 25 kg, `strings` 2 |
| `plasma`, `ions`, `cosmic_rays`, `waves`, `glow`, `field` | `plasma-probe`, `low-energy-ions`, `cosmic-ray-telescope`, `plasma-wave-receiver`, `ultraviolet-photometer`, and `magnetometer` on a boom of 5.2 m |

**Power against years.** Bus, radio and instruments draw 58.5 W, and a tenth is lost on the way, so 65 W have to be made. The three years are the edges and the middle of a crossing band as the planner may show it before the Study of the solar wind (CAM 2.9).

| Years after launch | One generator, W | Two generators, W |
|---|---|---|
| 0 | 157 | 314 |
| 20 | 109 | 217 |
| 42 | 81 | 161 |
| 83 | 49 | 98 |

One generator carries the probe through the middle of the band and leaves it silent at the late edge. A second one, with a control box for 320 W and electronics boxes of 60 L to hold it, adds 83 kg and carries all of it. The probe then weighs more than the 260 kg of its launcher, and all its instruments together weigh less than the second generator adds. It asks for a larger launcher. That is why `power-later` shows three figures and no advice. When power runs short, loads go by their priority (9.1). The instruments go first and the sender later, which alone needs 32 W. What holds the probe's aim and hears the Earth goes last.

**How far it is heard.** 121 au is where Voyager 1 left the bubble.

| Step, bit/s | Into 64 m of 1975, au | Into 70 m of 1995, au |
|---|---|---|
| 2 | 94 | 207 |
| 4 | 94 | 151 |
| 8 | 77 | 106 |
| 16 | 54 | 75 |
| 32 | 38 | 53 |
| 64 | 21 | 30 |

- **The slowest steps decide.** At 2 bit/s only one or two instruments speak at a time. All six make 27 bit/s. Which of them speaks is a tending decision of the Long Shot (CAM 2.9).
- **The carrier** is what a station holds on to. With a tenth of the power in it, a loop of 0.2 Hz loses the probe at 131 au, whatever the step. With a quarter it is 207. Both hold, and so do the first three rows for 64 m with its loop of 0.5 Hz, only while the ground also sends to the probe, which then sends the same signal back. A probe that hears nothing uses its own oscillator, and that wanders too much for a loop under 0.8 Hz (GNC-M16). The carrier is then lost at 104 au instead of 207, and at about 75 au into 64 m.
- **Warmth.** With its own 55 W under blankets and shutters it is 256 K inside near the Earth and 277 K in the dark.
- **Dose.** Walls of 11 mm are 3.0 g/cm² of aluminum. `tolerant` parts stand 50 krad, and the pass at 2.84 Jupiter radii gives 46 behind 2.74 g/cm² (CAM 2.9).

## 7.11 The other reference vehicles

These four are for later milestones. Their packages settle the blocks. What stands here is a sheet for each stage, which they start from: the rocket equation with the masses below, and nothing about loads.

**The small launcher** (rungs 7 to 9) is the booster of 7.9 with two stages on top.

| Stage | Empty, kg | Propellant, kg | Specific impulse in flight, s | Speed gained, m/s |
|---|---|---|---|---|
| First | 1,985 | 22,690 | 229 | 3,273 |
| Second | 430 | 3,700 | 278 | 4,187 |
| Third | 75 | 420 | 278 | 3,451 |
| **Together, 29,390 kg at liftoff** | | | | **10,911** |

The first stage is as light, and loses as much to its vanes, as in 7.9. Its peroxide is gone before its tanks are, so 140 kg stay in it. The line `speed-gained` counts both (7.6), and so does this table. An orbit 300 km up takes about 7,730 m/s, plus some 1,500 to 1,700 lost to gravity and air, less 400 from the turning Earth. So about 9.0 km/s are needed. What is left over is the allowance for walls and fittings that turn out heavier than our formulas say (6.5). Both upper stages burn alcohol in engines with an area ratio near 25, whose specific impulse the script of document 03 gives. The payload is 90 kg, instrumented last stage not counted. A joint stands between each two stages, a fairing covers the last, and spin motors on the last joint keep it pointed (8.4).

**The capsule launcher** (rungs 10 to 16) carries five to seven tonnes (CAM 2.9).

| Stage | Empty, kg | Propellant, kg | Specific impulse in flight, s | Speed gained, m/s |
|---|---|---|---|---|
| First | 14,000 | 205,000 | 285 | 4,126 |
| Second | 3,200 | 38,000 | 320 | 5,273 |
| **Together, 265,700 kg at liftoff** | | | | **9,400** |

The payload is 5,500 kg. It needs kerosene, two names that document 03 doesn't open yet (6.4), and 3.3 MN at liftoff from five to nine engines on one frame.

**The orbital capsule** is that of 7.9 with more days of stores, the power and communications families in place of the battery in its guidance unit, and an ablative shield. **The two-stage sounding rocket** (rung 5) is that of 7.8 with a second stage of the small launcher's kind. **The weather satellite and the lunar probe** are a bus, a power unit with cells, a radio and a camera. The lunar probe adds a plasma probe, a magnetometer and jets.

**No reference vehicle has a solid motor of 8.7** (CAM 2.3).

## 7.12 Results that join two parts

These stand in the `[solve]` table of the vehicle, beside the two of 5.2.

| Type this | Solves | Written as |
|---|---|---|
| Lands at | `chutes.main_diameter` | `chutes.main_diameter = "chutes.landing_speed = 8 m/s"` |
| The stage gives | the `barrel_length` of its fuel tank, with the other tank held to the same time | `alcohol.barrel_length = "stage1.speed_gained = 2.5 km/s"` |
| Parts at | `joint.push_energy` or `joint.push_impulse` | `joint.push_energy = "joint.parting_speed = 1.5 m/s"` |
| Runs for | `guidance.battery_energy` | `guidance.battery_energy = "guidance.battery_time = 60 min"` |
