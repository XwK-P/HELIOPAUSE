# 06 Checks and open points

## 6.1 Checks

An id is never used twice. The file format, `settle` and the promise that Bench and core agree have checks of their own, CON-23 to CON-25 of [technical design 06](../../tech/06-content-and-assets.md#74-checks-and-changes), and aren't repeated here. The tables of this folder are printed with enough digits for the tolerances below. A temperature is compared by its rise above 293 K. "Named" means by its id. No check waits for a time on a computer we don't have: BEN-10 and BEN-11 count work, and report the times.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| BEN-01 | Twelve engines: every figure of 3.12 for designs A to L, and for the supplied engine the column of 3.5 and the hours of 3.10 | Each is the one printed, within 2% | 3.5, 3.10 and 3.12, computed by our script with the simulation team's functions | Component test |
| BEN-02 | One change at a time: every row of 3.4 and the peroxide aboard below it, every row of 4.4, and both supplied tanks of 4.5 with the three figures that a vehicle gives them | Each figure is the one printed, within 2%. "Over" a number is met by any larger one | 3.4, 4.4, 4.5 | Component test |
| BEN-03 | Every price is real: each number of 3.3 and 4.3 moved up and down by a tenth of its default, on to the next whole step, and each other name of each choice but `contents`, one at a time, on the supplied article. A skin moves up only, because its range begins where it stands | Each move makes at least 1 of these worse by 0.1% or more: thrust, a specific impulse, dry mass, peroxide aboard, hours, the pressure an inlet needs, the time a full tank lasts, or the used share of a line of 5.5. 0 moves are free | Rule 2 of 1.2 | Component test |
| BEN-04 | The files hold what the tables say: ids, ranges, steps, defaults, what they touch, channels with all their columns, sensor counts, points to attach to, status, and the names of the entries of work, in 3.2, 3.3, 3.8 to 3.11, 4.2, 4.3, 4.7 to 4.10 and 5.3. The hours are the affair of BEN-01 and BEN-02 | 0 differences, and 0 values, channels or entries of work that aren't in a table | Documents 03 to 05 | Component test |
| BEN-05 | The Margin Sheet of the supplied article with the plan of 5.4 | All 33 lines of 5.5 are there, each in its group, with the values printed, within 2%. 0 lines are past a limit. The dose group is there and empty. The closest limit is `chug` | 5.5 | Component test |
| BEN-06 | What keeps its Heritage: each value of both families changed alone, and each sensor count | The subsystems that keep it are exactly those that 3.2, 3.3, 4.2 and 4.3 don't name. A changed sensor count gives a new block and keeps all. 0 differences | 1.5 | Component test |
| BEN-07 | No design closes: every example of 3.7 and 4.6, typed into the supplied engine or oxygen tank in the order printed. Then the supplied article with an alcohol tank and an engine that can't be made | Each gives the reason of its row, alone or with others that hold, and no design. The article gives the reasons of both parts, each with its part, and no design of any part. Where the last thing typed is one of the numbers of 3.3 or 4.3 and the design closed before it, the value offered closes, and one step from it toward what was typed doesn't. The limits are those of the two tables: 131.9 mm is the nearest throat for holes of 8 mm, 550 mm the nearest outlet, 5.00 bar the nearest inlet, and 0.5 mm the passage of the nearest engine where it was too narrow, within 1% | 3.7, 4.6 | Component test |
| BEN-08 | A bad design can be built and fired: the five designs of the last table of 5.6. Then three articles that this stand can't take: one with two oxygen tanks, one with a nozzle exit of 1.3 m, and one with an engine for 40 bar | For each of the five, the Commit names the line of its row as past, a unit is built and mounted, and the Commit to fire is taken. For each of the three, the parts are built, and the mount is refused with `wrong-propellant`, `does-not-fit` and `too-strong` | 2.5, 5.1 | Headless mission |
| BEN-09 | Typed results: the examples of 3.6, 4.6 and 5.2. Then a held thrust of 120 kN while chamber pressure goes from 16 to 20 bar in steps of 0.1 bar | Each solved value is the one printed, within 1%. The thrust stays within 0.1% of 120 kN at each of the 40 steps | 3.6, 4.6, 5.2. A step of the throat moves the thrust by 0.08% | Component test |
| BEN-10 | Work for an edit: 200 scripted edits, a quarter of them drags, with the supplied firing running at 1x. Reported beside it: the time from the input to the frame that shows figures, sheet, bill and shifted Lines | At most 1 call each of `settle` and `design` for an edit. Figures, sheet, bill and shifted Lines appear in the same frame. 0 runs start during a drag | 2.2. Times gate later: 95% within 50 ms on a Recommended computer and 80 ms on a Minimum one, with PLT-05 | Headless mission |
| BEN-11 | Work for the runs: 50 edits, in 10 of which a tank runs dry in some of the runs only. Reported beside it: the time from the end of the drag until the edges of all bands shown are solid | 49 runs for an edit, and 129 for those 10. All runs of an older draft are canceled. A band with a solid edge never belongs to an older draft: 0 cases | 2.2. PRE-M4. Times gate later, with PLT-05: 1.1 s, 3.1 s for those 10, and 10 s for the last width | Headless mission |
| BEN-12 | The shifted Lines against the new runs, for each number of 3.3 and 4.3 moved by 5% of its default, on to the next whole step, both ways, skins up only. Left out is a move after which the planned load no longer fits into the tank. Samples are lined up by event (PRE-M5) | Centers at most 0.10 half-widths apart and widths at most 10% apart, for every trace shown at first (2.1) | PRE-M7: 0.02 for an edit of 5% and 0.09 for one twice as large. The 10% is ours | Headless mission |
| BEN-13 | Sheet and Lines are one: the supplied article and designs B, D and G on the stand, after the runs. Compared are `throat-wall`, `coolant-outlet`, `chamber-pressure`, `pump-speed`, `pump-power`, `thrust-on-stand`, both suctions, `relief`, `outside-pressure`, `left`, `turbine-gas` and `nitrogen` | The sheet's value is the extreme of the run at the mean where 5.5 judges it, to the last bit. What `design` showed before the runs was at most 3% away, 10 K for temperatures, and 2% of the load or of what is aboard for `left`, `turbine-gas` and `nitrogen` | 2.2, 5.5. A start overshoots by 6 to 9%, and `design` counts 9% | Headless mission |
| BEN-14 | What a test would teach: the bands listed before each firing against the bands after it, for the rows of 2.6 without its fifth firing, in 20 campaigns with hardware surprises on. The row at 20 bar starts from the first day, in a copy of the campaign. A firing that stops early is repeated with the next seed and counted | Listed half-widths are those of 5.9 and 2.6 to 0.02 percentage points, and the days are those of 2.6 to 0.1. The band after a firing, read before `inspect` is done, is the listed one to a tenth of its width, unless the agency doesn't absorb a reading (PRE-M3). At most 3 firings are repeated | 2.6, 5.9, PRE-M3 | Headless mission |
| BEN-15 | "Teaches nothing new": five firings of number 7 with the supplied plan. Then, in a copy after the first of them, the plan at throttle 0.90 | The words stand beside the fifth and not beside the first four. The fourth and the fifth have `wear` past its limit. Beside the throttled plan stands which thrust it reaches, and never those words | 2.6. GDD 7.3, item 2 | Headless mission |
| BEN-16 | What is shown is what is charged: 100 seeded pairs of a design and a plan without a line past its limit, each built and fired | Hours and days of each job shown before the Commit equal those charged: 0 differences. Left out are `repair` and `rebuild`, and `refit` when the engine was lost | 5.7. GDD 7.4 | Headless mission |
| BEN-17 | The bill: a firing of the supplied article, the same with another engine, a unit of engine block 1 at each quality level from A to D, and the first unit of design B at levels C and A. Then the parts of the first bill: each job of 5.7, the dates, both repairs, and the drawings for holes of 2.5 mm. Then a firing with 400 and 300 kg aboard and three new units, a stand with other crews, sensors added to engine and tank, and the drawings for the supplied engine and for a tank with foam, among several built blocks and among none | 727 h and 5.1 days, 847 h and 6.1 days, 7,829 h, 5,872 h, 4,893 h and 3,914 h, 8,941 h and 27.9 days, and 12,073 h and 37.7 days. The jobs of the table in 5.7, in its order, with its hours and days. The fire 2.6 days after the plan is made and the stand free 2.5 days after the fire, both later by the days of the jobs that wait. 320 h and 2.0 days if the engine breaks, 3,000 h and 18.8 days after an explosion. 1,082 h of drawings, also when a block that is less alike was built last. With the smaller loads and the new units 280 h of `mount`, 27 h each of `load` and `make_safe`, and the fire after 4.35 days. Each sensor more adds 8 h to the building, 4 h to `check_out` and 2 h to `read_data`. The drawings go by the built block of the same family that leaves the fewest hours: 1,014 h for the engine and 83.5 h for the tank, and 3,460 h for an engine when none was built. Each within 1% | 1.7, 1.9, 5.7, 5.8 | Component test |
| BEN-18 | Every way to break it: each of the 15 rows of 5.6 in 20 campaigns with the supplied sensors and hardware surprises on. A campaign in which a flaw stops the engine first, or a ringing chamber in the row of many firings, is replaced by the next seed and counted | What the row says happens in at least as many of the 20 as its last column says. After `inspect`, the Why trace shows every event of the row's chain, in its order: 100%. Another cause stands beside it only with a tenth of the share or more. Where the engine lives, the trace is asked for at event 3. At most 3 campaigns of a row are replaced | GDD 3.3. PRE-M11 follows every cause with a share of 10% or more | Headless mission |
| BEN-19 | A sensor that isn't there: 70 s without `pump_speed`, the wall of steel without `throat_wall_temp`, the area ratio of 12 without `vibration`, and one engine fired until its bearing fails without `vibration`, each in 5 campaigns. An engine that survives is fired again. A campaign in which a flaw comes first is replaced by the next seed | The trace says "unknown beyond this point" and names that reading in 20 of 20. 0 links are guessed | GDD 5.10. A crossed limit is shown only by the channel that reads its quantity (document 15, event types) | Headless mission |
| BEN-20 | No power: the stand's `power` goes off with both tanks shut and at 2.0 bar, and stays off for an hour, in which the boiling oxygen lifts its tank to the relief pressure. Then the supplied plan is fired in two copies of one campaign. In one the power goes off 10 s after the start and on again 10 s later. In the other `engine.shutdown` is given 10 s after the start | Before and after the hour, both `gas_gauge`, `nitrogen_gauge` and `air_thermometer` read within 4.5% of full scale of the truth. All other channels say "no power". A Procedure that names one of these instruments doesn't pass its check. While the power is off, the true thrust in the first copy is that in the second within 1% of the rated thrust, at every step of 10 ms, and the valves of tanks and stand stay where they stood. The engine doesn't start again when the power comes back | 1.8, 3.8, 4.7. Three standard deviations of 1.5%. The 1% is ours | Headless mission |
| BEN-21 | The drawing is the design: inside diameters of throat, chamber and exit, chamber length and length of designs A to J, and inside diameter, barrel and length of both tanks, measured on the shapes. Then the walls and skins | At most 0.1 mm from the values and from the formulas of 3.5, 3.11 and 4.5, and 0.01 mm for walls and skins. The figures printed in 3.12 and 4.5 are rounded, to 1 and 10 mm | 3.11, 4.10 | Component test |
| BEN-22 | Drafts are free: 1,000 seeded edits, undos and rehearsals in a campaign with its clock paused | Every edit changes the draft, and the World's hash never changes. Every undo gives back the draft before it to the last bit. Hours charged: 0 | 1.4 | Headless mission |
| BEN-23 | In view: the Bench with the supplied article and with design E, in a window of 1280 by 720 points, at three quarters, once and twice the text size | What 2.1 calls always in view is whole, `burnout` and `tone` of design E with it: 0 cut or covered. Every other line is reached by scrolling the sheet | 2.1. GDD 8.7 | Software graphics |
| BEN-24 | The sheet answers the plan, the design and the units: the supplied article with the plans of the first table of 5.6, with each row of the table at the end of 5.5, and with the designs of the last table of 5.6. The igniter behind the propellant by each of the five delays of 3.8. The engines A to J of 3.12 with the plan of 5.4 | The lines named there have the values printed, within 2%, and those that are said to be past their limits are. 0 other lines are. Of the engines A to J only E and F are past a line of their own, as 3.12 says. A line that passes its limit names the moment | 3.8, 3.12, 5.5, 5.6 | Component test |
| BEN-25 | The bands of the first day: the supplied article and the draft of 5.8 | Each half-width of 5.5 is the one printed, within 10%. 0 lines of the supplied article say "may pass its limit". Of the draft, `tone` does | 5.5, 5.8 | Headless mission |
| BEN-26 | A Commit waits for its band: 50 Commits to start the count, each in a fresh copy of one campaign and asked for within 100 ms after an edit of the plan | The band kept with each is the one from finished runs of the last plan, to the last bit: 50 of 50 | 2.2 | Headless mission |
| BEN-27 | What breaking it costs: a firing that ends in F03, an alcohol tank crushed while it is drained with the engine off, and a firing that ends in F07 | The stand is closed for 2.0, 2.0 and 18.8 days after `inspect`, each within 0.1. Lost are the engine, the tank, and all three units. `refit` is charged for the second alone, and every other job as planned | 5.7 | Component test |
| BEN-28 | What is drawn is what is read: every figure, state word and reason on the drawn Bench, for the supplied article, designs B and E, and the first example of 3.7 | Each equals what the headless program reads, to the last digit shown: 0 differences | 2.11 | Software graphics |
| BEN-29 | A sensor added to a finished unit: a second `vibration` on number 8 | The unit is of a new block and keeps its serial number, wear, biography and hidden truth. All five subsystems keep their Heritage. Charged: 8 h and 0.5 day | 1.4, 5.7 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/content` | BEN-04 |
| `stand/shapes` | BEN-21 |
| `stand/design` | BEN-01, 02, 03, 05, 06, 07, 09, 17, 24 |
| `stand/calendar` | BEN-27 |
| `stand/wiring` | BEN-20 |
| `stand/bands` | BEN-12, 13, 15, 25 |
| `stand/bench` | BEN-23 |
| `stand/game` | BEN-08, 10, 11, 14, 16, 18, 19, 22, 26, 28, 29 |

BEN-14, 18 and 19 build new designs in a running campaign, and only `stand/game` joins the design calculation to it.

What a machine can't measure is on the feel list: whether dragging a dimension feels like shaping an engine, and whether the sheet tells a newcomer which value to try next.

**The parts that fly.** The same rules hold. "Its tables" are the tables of a section in documents 08 and 09: values, figures, channels, lines and work. Rows that print whole vehicles are met by the program's own calculation, which has to find the same walls.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| BEN-30 | The slice's vehicle: every part of `base.first-hop` with the values of 7.9, joined and settled | Each mass and load of the tables in 7.9 is the one printed, within 2%, liftoff mass and length within 1%. The skins `auto` of tail, middle, neck and both barrels end at the steps in the last column of its table of loads, or at the next one up or down where the load is within 2% of what a step holds, whatever order the parts are listed in | 7.4, 7.9 | Component test |
| BEN-31 | The channels of the seven kinds in the slice's vehicle (8.1 to 8.4, 8.6, 9.4 and 9.5): ids, types, ranges, states, defaults, "always", rows, `axis` and `position`. Then the same capsule without its bag, its tower and its cabin, one at a time, and each `type` of an instrument | 0 differences from the tables. A channel "with" something is on the Console when the design has it, and isn't when it hasn't: 0 exceptions | 7.2, documents 08 and 09 | Component test |
| BEN-32 | One unit steers: the slice's vehicle with the gyros of both its guidance units running, then those of the capsule off, then both off, and after the joint has opened. In each state the pitch is set 5° away | The vanes and rudders follow the capsule's unit, then the booster's, then nobody. After the joint opens, the capsule's setting moves the jets alone. 0 orders reach a part across an open joint | 7.5, 8.2 | Headless mission |
| BEN-33 | The sheet of a vehicle: `base.first-hop` with its plan | All lines of 7.6 that have what they need are there, each in its group. Each value is the one in the table "The sheets of the two reference rockets" of 7.8, within 3%, but `steering` within 5 of its percentage points and `stability` within 0.1 diameters. `wind` and `crew-load` only have to be there. 0 lines are past a limit | 7.6, 7.8, 7.9 | Component test |
| BEN-34 | Hull, guidance, recovery and instruments: every row of their tables, and what the files hold | Figures within 2%, hours within 1%. 0 differences in ids, ranges, steps, defaults, touches, channels, lines and entries of work | 8.1 to 8.3, 9.5 | Component test |
| BEN-35 | Every price is real, for the four kinds of BEN-34: each number moved up and down by a tenth, or by one step if that is more, and each other name of each choice, from the designs of the table "What counts as worse" below | Each move makes at least 1 of the figures in that table worse by 0.1% or more, or adds 0.1 kg. 0 moves are free | Rule 2 of 1.2 | Component test |
| BEN-36 | The first sounding rocket flies: `base.sounding-rocket` straight up in still air. The same with the water kept. Then every other change of the table in 7.8 but the early cutoff, whose tumble may break the rocket | Peak 208 km and landing at 8.3 m/s, each within 5%. It is above 60° to its path from the peak down to the parachute. With the water kept it is lost, and the trace names the valve. Each peak is the one printed, within 5% | 7.8, a point mass with the drag of AER-M8 | Headless mission |
| BEN-37 | Walls follow the vehicle: `wind_allowance` of `base.sounding-rocket` from 500 to 6,000 Pa rad in 12 steps, as a draft and as a block that exists | In the draft each `auto` skin is the thinnest step that holds its `line_load`: one step less fails in 100% of the cases where it isn't the thinnest sheet. The block keeps its walls at every step, and its line `line-load` turns to past where the load passes `load_held` | 7.4 | Component test |
| BEN-38 | What keeps a vehicle from standing: one example for each reason of 7.7 but `no-skin-left`, that of `walls-never-settle` with the limit of passes set to 1, and for each row of the tables "Reason" in 8.1 to 8.3 | Each gives its reason and no other. In the cases of 7.7 the parts can be built and the Commit that puts them together is refused, but `walls-never-settle` refuses the parts too | 7.7, 8.1 to 8.3 | Component test |
| BEN-39 | Work for an edit of a vehicle: 200 scripted edits of `base.sounding-rocket` and `base.first-hop`, a quarter of them of `wind_allowance`. Reported beside it: the time until sheet and figures appear | At most 6 passes of `settle` over the vehicle and 1 call of `design` for each part in each pass. A part whose given figures a pass leaves as they were isn't computed again | 2.2, 7.4. Times gate with BEN-10 | Headless mission |
| BEN-40 | Fairing, power and radio in the two-stage launcher, the joints between its stages, and the sheet of each stage in 7.11 | Figures of 8.4, 8.5, 9.1 and 9.2 within 2% for the rows without generators. Speed gained by each stage within 1% | 7.11, 8.4, 8.5, 9.1, 9.2 | Component test |
| BEN-41 | Power, radio and bus: every row of their tables, and what the files hold. Prices as in BEN-35, from the designs of the same table. An example for each reason of 9.3, and for `no-skin-left` of 7.7 | As BEN-34, BEN-35 and BEN-38 | 7.7, 9.1 to 9.3 | Component test |
| BEN-42 | The reference probe: masses, power at the three edges of its band with one generator and with two (`rated_power` 320 W and `box_volume` 60 L with the second), reach at six steps into two stations, warmth near the Earth and far out | Masses within 2%, power within 2 W, reach within 3%, warmth within 5 K. `power-later` is past its limit at the late edge with one generator and at no edge with two | 7.10. CAM 6.5 asks for the three figures | Component test |
| BEN-43 | Closed until its Study: a campaign on its first day, then after each Study of CAM 2.3 that opens a family or a technology | Before: 0 mentions of the kind, the names of the technology or their values in families, choices, lists of tests, reasons and words. After: the kinds and names of its row in 7.1, both kinds of a family together, and nothing else | 7.1, 2.9, GDD 6.7 | Component test |
| BEN-44 | Capsule, jets, joint and fairing: every row of their tables, what the files hold, and prices as in BEN-35, from the designs of the same table. An example for each reason of 9.4, and the six cabins of 10.6 | As BEN-34, BEN-35 and BEN-38. Each clock is the one printed, within 2% | 8.4 to 8.6, 9.4, 10.6 | Component test |
| BEN-45 | Life support is planned once and then silent: a flight of 12 hours in the first cabin of 10.6, with a battery of 8,000 Wh and everything as planned. The same with a fan that stops at 6 h, and with a leak of 0.10 kg/h of oxygen from 6 h on | In the first flight 0 calls, cautions or panels are about air, water or food. With the fan there is 1 caution, `fan_set` reads `second` within 60 s, and the clocks stay as they were. With the leak there are 1 to 3 calls, all for the clock `oxygen`, the first within 10 min of the forecast leaving its band. In all files 0 controls, jobs or reminders are for servicing | 10.5 to 10.7, GDD 7.7 | Headless mission |
| BEN-46 | Use, teardown and overhaul: an engine fired once, taken apart, overhauled and fired again. Then two and four engines of its block taken apart. One guidance unit with a gimbal, one set of jets and one battery used to their lines | The one engine's use follows 10.1 and 10.4 exactly. `wear` of the next engine is known to the widths of 10.3, within half a point. The hours charged are those shown before the order. Each of the three lines turns to past at the count that 10.1 names | 10.1 to 10.4, PRE-M3, FLR-M2 and M6 | Headless mission |
| BEN-47 | Solid motor: every row of its table, what its file holds, an example for each of its reasons, among them three pieces over the default throat, and prices as in BEN-35, from the design of the same table | As BEN-34, BEN-35 and BEN-38. The three pieces give `no-case-holds` and no design | 8.7 | Component test |
| BEN-48 | The sheet of `base.sounding-rocket` with its plan | As BEN-33 | 7.6, 7.8 | Component test |

**Who has to make them pass** (the packages may move them among each other):

| Package | Checks |
|---|---|
| `seat/definitions` | BEN-30, 31 |
| `seat/game` | BEN-32 |
| `handover/margins` | BEN-33 |
| `orbit/families` | BEN-34, 35, 37, 38, 48 |
| `orbit/game` | BEN-36, 39, 45, 46 |
| `orbit/launcher` | BEN-40 |
| `release/families` | BEN-41, 42 |
| `release/crew-families` | BEN-44 |
| `release/solid-motors` | BEN-47 |
| `release/campaign` | BEN-43 |

**What counts as worse** in BEN-35, 41, 44 and 47. Mass and hours count for every kind, and the mass of a capsule is that with its tower. "Small" is worse when it grows, "large" is worse when it shrinks.

| Kind | Start from | Small | Large |
|---|---|---|---|
| Hull section | A tail with one engine mount, a frame for 120 kN, four fins with rudders, a skin of 2.0 mm and 500 kg of water. 20 kN/m to hold | | `load_held` times its circumference, `volume`, `frame_thrust`, area of all fins, `rudder_force`, `ballast_mass`, the limit of `skin-heat` for its metal, how many `engines` |
| Guidance unit | Defaults | `power` | `battery_time`, `radio_reach`, side force of a pair of vanes or a gimbal, `copies`, and the order of names in `program` and `inertial_unit` (8.2) |
| Parachute pack | Defaults, 700 kg | `landing_speed`, pressure when the main opens, its pull while held and after the cut, height used until it is open | the three ratings, `floats`, `beacon_hours` |
| Joint | Defaults with 1,000 N s to spin. Then `small-motors` of 1,000 N s | | `load_held` times its circumference, `parting_speed`, `spin_impulse`, `push_impulse` |
| Fairing | Defaults | `diameter` over `nose_length`, for its drag | `volume` |
| Jets | Defaults | `valve_power` | impulse aboard, `turn_power`, axes that `layout` can turn about and move along, `strings` |
| Solid motor | Defaults, rated for 55 bar | `peak_pressure` over `rated_pressure` | `propellant_mass` times `isp_vacuum`, `isp_vacuum`, `burn_time`, `thrust_vacuum` |
| Power unit | Defaults. Then two `silicon-germanium`, 320 W, without cells and battery | Heat it gives off | Power in sunlight, power new and after 42 years, `cover_glass`, `battery_energy`, swings the battery stands, `rated_power`, `spares` |
| Radio | That of the reference probe (7.10) | `power` | `beam`, reach at 1 and at 128 times the slowest step into the 26 m of 1964, `slowest_rate`, `transponder`, `spares` |
| Bus | Defaults with 90 kg, heaters of 10 W, 4 Mbit and walls of 3 mm | `power`, how full the boxes are, `warm` away from 288 K, `dark` under 253 K, `spin_rate` | `room`, `surface_area`, `rated_mass`, dose the parts stand, `box_wall`, `spin_rate`, three axes over spin, `data_store`, `spares` |
| Capsule | That of `base.first-hop` with three retro motors of 133 kN s and 50 mm off center | Mass over its base area, one over the root of `cap_radius`, `fire_growth`, no bag | `volume`, `shield_thickness` and its mass on each square meter, `balance_offset`, `retro_impulse`, `retro_motors`, `crew`, `escape_thrust`, `couch_stroke`, `cabin_pressure`, room for each person, the four clocks |
| Instrument | `magnetometer` on 5.2 m, and `camera` | `power`, what the field is off by, what the camera can just tell apart | The bits a second of 9.5 |

A choice that forces another value takes it along: `steering` its angle and vanes, `push` its energy or impulse, `three-axis` a `spin_rate` of 0, `ablator` 40 mm of it, and `none` a 0 for everything that hangs on it. `oxygen-nitrogen` stays at the pressure of the start. The `type` of an instrument isn't moved, because it says what the part is. The evidence script makes these moves, 202 of them, and finds none that is free.

On the feel list: whether a player who has built three rockets still finds the one value that matters, and whether taking an engine apart feels like finding out or like paying.

## 6.2 The six decision tests (GDD 2.6)

| Question | Designing an engine and a tank | Paying for a firing | What a test would teach |
|---|---|---|---|
| 1. Which noun? | Article | Site, for its workforce and queue | Record |
| 2. Prediction, Commit, finding out, hand-over | The sheet and the Lines are the prediction. The Commit is to build. The firing finds out. The block is what a Procedure is certified on | The bill is the prediction, exact by design. The Commit that starts the count spends it. Serves the firing | The forecast band is the prediction, and the firing shows whether it was right. Serves the choice of the next firing |
| 3. Which place? | The Bench | The Bench, and the date on the Manifest | The Bench |
| 4. Headless, and against what? | Yes, with the same functions. Engine and tank against published hardware in documents 02 and 03 (Redstone A-7 and others). Our twelve designs are a second calculation, not an outside reference | Yes. The pace against the Redstone stand's record (5.7). No outside reference for single jobs | Yes. PRE-M3 has its own checks |
| 5. Help: work or outcome? | Not Help. Typing a thrust in place of a throat saves arithmetic and changes no engine | Not Help | Not Help |
| 6. Feel-review time | One moment: the first change to an engine, and what the player says it did | None | None |

| Question | Joining a vehicle | Taking a unit apart | Planning a crew's air, water and food |
|---|---|---|---|
| 1. Which noun? | Article | Article, and what it teaches goes to the Record | Article |
| 2. Prediction, Commit, finding out, hand-over | The sheet of the vehicle is the prediction, the Commit is to put it together, the flight finds out, and the block is what a Procedure is certified on | The width it would leave is the prediction. The Commit spends days on it. The reading finds out | The four clocks are the prediction. The Commit is that of the flight. They are heard only when it goes otherwise |
| 3. Which place? | The Bench | The Bench, and the date on the Manifest | The Bench |
| 4. Headless, and against what? | Yes. The slice's vehicle against Mercury-Redstone 3 (7.9), masses against published hardware (6.6) | Yes, against PRE-M3. No outside reference | Yes. Rates against CRW-M1, stores against Mercury |
| 5. Help: work or outcome? | Not Help | Not Help | Not Help |
| 6. Feel-review time | One moment: the first rocket that the player lengthens | None | None. If a player has to think of it twice, it has failed |

## 6.3 What this document needs from others

**Procedures, the Console and the Record** have first halves of their own now ([Procedures](../procedures/README.md), [Record](../record/README.md)). What we asked of them and of the technical design is settled:

| Question | Answer |
|---|---|
| The supplied Procedure for a firing | Procedures 2.1, as 5.4 describes it. Each row of the first table of 5.6 changes one or two of its values |
| Which readings raise a caution or a warning | Procedures 4.6 |
| How a waiver names a line, and which values of the plan are conditions of an Envelope | Procedures 4.11 |
| How a player looks at a gauge that is on no Console | Procedures 5.9 |
| What stands beside a subsystem, a figure and a unit, and the first day | REC 6.2, 6.3, 6.5 and 6.7 |
| What a trace says where a reading is missing (BEN-19) | REC 4.5 and 4.11 |
| How the stand's two loads know the capacity of a tank (5.3) | The schema `work.test-stand/1` holds the rule: technical design 06, section 7.2 |

**The interface direction**

- **Marks for its table of styles** (its 2.1, IFC-01): the band that isn't worked out yet, with a dotted edge and the tag APPROXIMATE (2.2), the bar of a line past its limit, outlined twice (1.6), and the triangle on a changed subsystem (1.5).
- **Two more Commits** for its section 5 and IFC-13: to build a unit, and to change the sensors of one.

**Sites, logistics and the Manifest**

- The values of 5.3 and the Site's hours in 5.7 pass to that document. It may change numbers and must keep the names of jobs, or tell us.
- Whether the workforce on Earth is one pool or held per Site (GDD 14.4). Here the stand has a crew of its own, and the assembly building has one that builds and one that fits sensors.
- What the first pad bears: 35 t, 20 m and 2.5 m across are first figures of ours (7.7).
- How a queue is ordered beyond the rule of 5.7, whether two jobs can overlap, what a later unit of a block costs, and what a canceled build gives back.

**The campaign** ([campaign document](../campaign/README.md), 1.5, 2.2 and 2.5)

- It gives the agency four built engines on the first day, and we lean on that (5.9). It doesn't name the two tanks and their six fillings, or the six firings behind the Heritage. Those are ours until it does.
- Its minutes 7 to 15 are a second firing that fails. 5.10 says which plan does that surely.
- It keeps all families of the first day open, and so do we: nothing in 3.2 and 4.2 waits for a Study.
- Its probes need jets to point their dish (7.10), and its 2.9 and 2.10 don't list reaction control among what they open.

**The simulation**

- **Document 15:** new runs at every edit and not only after a move of 5% (PRE-M7, our 2.2).
- **Loads of a stack in wind** (STR-M2) with fins and rudders, and what salt water does to an engine (10.4). Our figures are first ones.

**The technical design,** for the parts that fly. All of this stands in it now ([06](../../tech/06-content-and-assets.md#7-content-as-text), 7.1 to 7.3):

- **What a vehicle gives a part** (7.4): figures such as `line_load`, which a schema of a part may name as inputs, and passes of `settle` over a vehicle in which a wall only ever grows, 20 at most.
- **`[values]` of a vehicle,** with one key now (7.3), and solved pairs in a vehicle's `[solve]` (7.12).
- **New kinds of point:** `ring`, `inside` with a `height`, and `skin` (7.3).
- **Channels that a design may not have:** a new field `if` on a channel, an expression over numbers and constants (7.2). Then new kinds of channel (below), and the fields `axis` and `position` (7.2).
- **What a part was sized for, in its block:** the figures that a vehicle gave it (7.4), beside its values. The hours of a guidance unit also hang on how many engines it steers, so the cost of a unit depends on its block alone.
- **The loads of a part:** a table `[loads]` in a family file, with the power and the priority of each (9.1).
- **One more reason of `settle`:** `walls-never-settle` (7.7).
- **Jobs that wait for an order:** `teardown`, `overhaul`, and `refit` after a flight (10.3, 10.4).

| New kind | Dimension | Shown in |
|---|---|---|
| `command.stick` | a plain number, back to 0 when let go | a share |
| `measure.state` | true or false | yes or no |
| `measure.angle` | angle | ° |
| `measure.turn` | angle per time | °/s |
| `measure.voltage` | voltage | V |
| `measure.power` | power | W |
| `measure.signal` | power, by its logarithm: a scale that begins at −180 dBm and not at 0 | dBm |
| `measure.dose`, `measure.dose-rate` | absorbed dose, and per time | krad, mGy/h |
| `measure.field` | magnetic field | nT |
| `measure.speed`, `measure.count-rate` | speed, and one per time | m/s, 1/s |

**Procedures, the seat and the Record,** for the parts that fly

- **The readings of `nav`,** the laws of the stick, "The positions" and "Who flies" are theirs. The names of controls are ours, and stand in documents 08 and 09.
- **A Procedure that lets the water go** for the sounding rocket (7.8), and the order of stages (7.5).
- **How certification looks at a vehicle:** which lines of 7.6 are conditions of an Envelope, and what a changed part takes away. The sheet gives every line and its limit.
- **REC 6.3** for a vehicle: Heritage is held by the parts and their subsystems. The vehicle itself has a biography and no Heritage of its own.

**Production:** the stand for 400 kN of 7.9, before the first crewed flight. The player fires the larger engine there first, as Puyang decided on 29 December 2026.

## 6.4 Later names

Not in the files, not on the Bench, and not promised. They are the names we expect a choice to grow by, so that nobody closes a door on them.

| Choice | Later names | Needed from |
|---|---|---|
| `propellants` | `lox-rp1`, `lox-lh2`, `nto-mmh` and others of document 02, each with its own range of mixture ratios | Orbit and return |
| `cycle` | `pressure-fed`, `gas-generator`, then expander and staged cycles | Orbit and return |
| `cooling` | `tubes`: the same alcohol jacket with a hot wall of thin tubes, which large engines need (PRP-M6). `ablative`, `radiative` | Orbit and return |
| `injector` | `unlike`, `pintle`, `coaxial` for hydrogen | Orbit and return |
| `build` | A class made to be flown again, 1.25 times the mass and work of `conventional` | Era III |
| `pressurization` | `bottled-helium` (4.12). Then `heated-gas`, `own-vapor` | The first rocket. Orbit and return |
| `construction` of a tank | `stiffened`, common domes | Orbit and return |
| `steering` of a guidance unit | `verniers` | Orbit and return |
| `cells` | `silicon-1977`, `gallium-arsenide` and others by the years of THP-M12 | After Era I |
| `battery` | `nickel-hydrogen`, `lithium-ion` (THP-M13) | After Era I |
| `generator` | Fission reactors, as a family of their own (THP-M16) | Era IV |
| `band` of a radio | `8400-mhz`, `32-ghz` | After Era I |
| `propellant` of jets | `helium`, electric thrusters as a family of their own | After Era I |
| `shield` | Tiles and other shields that fly again | Era III |
| What takes up carbon dioxide | `molecular-sieve`, `amine-bed`, then machines that win back oxygen and water (CRW-M7) | Longer stays, and Era IV |
| Joints | `docking`, side boosters | The docking prototype, and later |

## 6.5 Open points

- **The first figures** are guesses until somebody plays: every hour in 3.10, 4.9 and 5.7, the Site's values in 5.3, the cost of a sensor in 1.8, the needs of the gate in 5.4, the 1.5% of a gauge, and the bounds of 0.5 mm, 10 mm and 12 holes in 3.7. The first playable stage is there to change them.
- **The times of 2.2,** from 5 ms to 10 s, haven't been measured on any computer.
- **Whether 48 runs fit into a second** hangs on how fast one firing can be flown, which nobody has tried.
- **Four engines on hand** are enough for about 50 firings, if the player lets each bearing run to its end, as the words for `wear` allow. If players run out before the first design of their own is ready, the number of units is the first thing to change, not the physics.
- **First figures of the second half** are marked F, one by one. The ones that matter most are those of wear and teardown (10.3), the work of every kind, and what sea water does.
- **Our walls are too light.** STR-M2 computes a booster that weighs half of the Redstone (7.9). Real stages carry brackets, doors, pipes and paint. The growth allowance of 4.5 covers a part of that. If playtests show rockets that are too easy, the factor of 1.80 in 8.1 is the first number to change.
- **An abort after the tower is gone.** The push of the joint, 5.5 m/s on the hop, clears the capsule of a booster without thrust only where the air presses with less than about 0.2 kPa, so the flight's text waits for that (Procedures, 10.5). No line of the sheet says it.
- **Twelve designs are checked, and most of the space isn't.** CON-24 tries 1,000 random drafts for closing, not for being right. The published engines in document 02 are the real test.

## 6.6 Sources outside the project

| Used for | Source |
|---|---|
| Pace of a stand (5.7) | [Redstone Test Stand](https://en.wikipedia.org/wiki/Redstone_Test_Stand): 362 static tests, 1953 to 1961 |
| Repair after an explosion (5.7) | [J. Johnstone on testing in the 1950s](https://enginehistory.org/Rockets/hjohnstone.shtml): "We rebuilt the facility and static fired an engine in 21 days" |
| Hours to build an engine (1.9) | [University of Maryland, vehicle costing](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L07.costing/483F24L07.costing.pdf): first unit 0.2829 m^0.662 million dollars of 2023, m in kg |
| Water let go in flight (7.8) | [Project Highwater](https://en.wikipedia.org/wiki/Project_Highwater): two Saturn I flights in 1962, at 105 and 167 km |
| Fits through real hardware, marked R (documents 08 and 09): | |
| Capsule, tower, retro motors, bag, cabin | [Weights of crewed spacecraft](https://ntrs.nasa.gov/api/citations/19710015949/downloads/19710015949.pdf), [a mass breakdown for crew systems](https://ntrs.nasa.gov/api/citations/19740075856/downloads/19740075856.pdf), [Mercury's life support](https://ntrs.nasa.gov/api/citations/19670029737/downloads/19670029737.pdf), [the last Mercury flight](https://ntrs.nasa.gov/api/citations/19630012071/downloads/19630012071.pdf) |
| Parachutes | [Mercury's landing system](https://ntrs.nasa.gov/api/citations/19670008816/downloads/19670008816.pdf), [large ribbon parachutes](https://ntrs.nasa.gov/api/citations/19960047493/downloads/19960047493.pdf), [parachutes of sounding rockets](https://ntrs.nasa.gov/api/citations/19700020646/downloads/19700020646.pdf) |
| Gyros, programs, telemetry | [The Vanguard launching vehicle](https://archive.org/stream/TheVanguardSatelliteLaunchingVehicle/The%20Vanguard%20Satellite%20Launching%20Vehicle_djvu.txt), [a survey of inertial units](https://ntrs.nasa.gov/api/citations/19750009327/downloads/19750009327.pdf), [payloads of sounding rockets](https://ntrs.nasa.gov/api/citations/19650013572/downloads/19650013572.pdf) |
| Fins, nose, fairing, jets | [The Aerobee sounding rockets](https://www.sierrafoot.org/x-15/ebooks/The%20Aerobee%20Sounding%20Rockets.pdf), [mass estimating relations](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L08.MERs/483F24L08.MERsx.pdf), [small valves and jets](https://ntrs.nasa.gov/api/citations/19730005053/downloads/19730005053.pdf) |
| Power, radio, bus, recorder | [Mariner 4](https://ntrs.nasa.gov/api/citations/19670005554/downloads/19670005554.pdf), [Pioneer 6 to 9](https://ntrs.nasa.gov/api/citations/19730009155/downloads/19730009155.pdf), [Pioneer 10 and 11](https://ntrs.nasa.gov/api/citations/19750012367/downloads/19750012367.pdf), [spacecraft batteries](https://ntrs.nasa.gov/api/citations/19730004322/downloads/19730004322.pdf), [tape recorders](https://ntrs.nasa.gov/api/citations/19730006498/downloads/19730006498.pdf) |
| Instruments | [Those of Pioneer 11](https://ntrs.nasa.gov/api/citations/19750002051/downloads/19750002051.pdf), [those of Voyager](https://ntrs.nasa.gov/archive/nasa/casi.ntrs.nasa.gov/19770079866.pdf), [those of Explorer 1](https://ntrs.nasa.gov/api/citations/19630040001/downloads/19630040001.pdf) |
| Dollars to hours (1.9) | [200,000 dollars of the year 2000 for one person's year](https://core.ac.uk/download/357604024.pdf) |
