# 06 Checks and open points

## 6.1 Checks

An id is never used twice. The file format, `settle` and the promise that Bench and core agree have checks of their own, CON-23 to CON-25 of [technical design 06](../../tech/06-content-and-assets.md#74-checks-and-changes), and aren't repeated here. The tables of this folder are printed with enough digits for the tolerances below. "Named" means by its id.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| BEN-01 | Ten engines: every figure of 3.12 for designs A to J, and the column of 3.5 for the supplied engine | Each is the one printed, within 2% | 3.5 and 3.12, computed by our script with the simulation team's functions | Component test |
| BEN-02 | One change at a time: every row of 3.4, every row of 4.4 and both supplied tanks of 4.5 | Each figure is the one printed, within 2%. "Over" a number is met by any larger one | 3.4, 4.4, 4.5 | Component test |
| BEN-03 | Every price is real: each number of 3.3 and 4.3 moved up and down by a tenth of its default, on to the next whole step, and each other name of each choice but `contents`, one at a time, on the supplied article. A skin moves up only, because its range begins where it stands | Each move makes at least 1 of these worse by 0.1% or more: thrust, a specific impulse, dry mass, peroxide aboard, hours, the pressure an inlet needs, the time a full tank lasts, or the used share of a line of 5.5. 0 moves are free | Rule 2 of 1.2 | Component test |
| BEN-04 | The files hold what the tables say: ids, ranges, steps, defaults, what they touch, channels with all their columns, sensor counts and status of 3.2, 3.3, 3.8, 3.9, 4.2, 4.3, 4.7, 4.8 and 5.3. Work is compared by its hours at designs A to J and at the ten tanks of 4.4 | 0 differences, and 0 values, channels or entries of work that aren't in a table | Documents 03 to 05 | Component test |
| BEN-05 | The Margin Sheet of the supplied article with the plan of 5.4 | All 33 lines of 5.5 are there, each in its group, with the values printed, within 2%. 0 lines are past a limit. The dose group is there and empty. The closest limit is `chug` | 5.5 | Component test |
| BEN-06 | What keeps its Heritage: each value of both families changed alone, and each sensor count | The subsystems that keep it are exactly those that 3.2, 3.3, 4.2 and 4.3 don't name. A changed sensor count gives a new block and keeps all. 0 differences | 1.5 | Component test |
| BEN-07 | No design closes: every example of 3.7 and 4.6, typed into the supplied engine or oxygen tank in the order printed | Each gives the reason of its row, alone or with others, and no design. Where the last thing typed is one of the numbers of 3.3 or 4.3 and the design closed before it, the value offered closes, and one step from it toward what was typed doesn't | 3.7, 4.6 | Component test |
| BEN-08 | A bad design can be built and fired: the five designs of the last table of 5.6. Then two articles that this stand can't take: one with two oxygen tanks, and one with an engine that is 1.3 m across | For each of the five, the Commit names the line of its row as past, a unit is built and mounted, and the Commit to fire is taken. For each of the two, the parts are built, and the mount is refused with `wrong-propellant` and with `does-not-fit` | 2.5, 5.1 | Headless mission |
| BEN-09 | Typed results: the examples of 3.6, 4.6 and 5.2. Then a held thrust of 120 kN while chamber pressure goes from 16 to 20 bar in steps of 0.1 bar | Each solved value is the one printed, within 1%. The thrust stays within 0.1% of 120 kN at each of the 40 steps | 3.6, 4.6, 5.2. A step of the throat moves the thrust by 0.08% | Component test |
| BEN-10 | Speed of an edit: 200 scripted edits, a quarter of them drags, with the supplied firing running at 1x. Time from the input to the frame that shows figures, sheet, bill and shifted Lines | 95% within 50 ms on a Recommended computer and within 80 ms on a Minimum one. None over 160 ms | 2.2. Technical design 08, section 5 | Graphics card |
| BEN-11 | Speed of the runs on a Minimum computer: after each of 50 edits, counted from the end of the drag, the time until the edges of all bands shown are solid, and until their width doesn't change any more. In 10 of the edits a tank runs dry in some of the runs only | 95% solid within 1.1 s, or 3.1 s for those 10, and at their last width within 10 s. A band with a solid edge never belongs to an older draft: 0 cases | 2.2, with the 100 ms of rest | Graphics card |
| BEN-12 | The shifted Lines against the new runs, for each number of 3.3 and 4.3 moved by 5% of its default, on to the next whole step, both ways, skins up only. Samples are lined up by event (PRE-M5) | Centers at most 0.10 half-widths apart and widths at most 10% apart, for every trace shown at first (2.1) | PRE-M7: 0.02 for an edit of 5% and 0.09 for one twice as large. The 10% is ours | Headless mission |
| BEN-13 | Sheet and Lines are one: the supplied article and designs B, D and G on the stand, after the runs | For every line that a trace shows, the sheet's value is the extreme of the run at the mean where 5.5 judges it, to the last bit. What `design` showed before the runs was at most 1% away, and 10 K for temperatures | 2.2, 5.5 | Headless mission |
| BEN-14 | What a test would teach: the bands listed before each firing against the bands after it, for the rows of 2.6 without its fifth firing, in 20 campaigns with hardware surprises on. A firing that stops early is repeated with the next seed and counted | Listed half-widths are those of 5.9 and 2.6 to 0.02 percentage points, and the days are those of 2.6 to 0.1. The band after a firing is the listed one to a tenth of its width, unless the agency doesn't absorb a reading (PRE-M3). At most 3 firings are repeated | 2.6, 5.9, PRE-M3 | Headless mission |
| BEN-15 | "Teaches nothing new": five firings of number 7 with the supplied plan | The words stand beside the fifth and not beside the first four. The fourth and the fifth have `wear` past its limit | 2.6. GDD 7.3, item 2 | Headless mission |
| BEN-16 | What is shown is what is charged: 100 seeded pairs of a design and a plan without a line past its limit, each built and fired | Hours and days of each job shown before the Commit equal those charged, `repair` left out: 0 differences | 5.7. GDD 7.4 | Headless mission |
| BEN-17 | The bill: a firing of the supplied article, the same with another engine, a unit of engine block 1 at each quality level from A to D, and the first unit of design B | 727 h and 5.1 days, 847 h and 6.1 days, 7,829 h, 5,872 h, 4,893 h and 3,914 h, and 8,941 h and 27.9 days, each within 1% | 1.7, 5.7, 5.8 | Component test |
| BEN-18 | Every way to break it: each of the 15 rows of 5.6 in 20 campaigns with the supplied sensors and hardware surprises on. A campaign in which a flaw stops the engine first is replaced by the next seed and counted | What the row says happens in at least as many of the 20 as its last column says. After `inspect`, whenever a part has failed, the Why trace reaches the first event of the row's chain: 100%. At most 3 campaigns of a row are replaced, and there the trace ends at the flaw | GDD 3.3 | Headless mission |
| BEN-19 | A sensor that isn't there: 70 s without `pump_speed`, the wall of steel without `throat_wall_temp`, the area ratio of 12 without `vibration`, and one engine fired until its bearing fails without `vibration`, each in 5 campaigns | The trace says "unknown beyond this point" and names that reading in 20 of 20. 0 links are guessed | GDD 5.10. In these four, no other evidence shows the event (document 15, event types) | Headless mission |
| BEN-20 | No power: the stand's `power` goes off with both tanks shut and at 2.0 bar, and stays off for an hour, in which the boiling oxygen lifts its tank to the relief pressure | Before and after, both `gas_gauge`, `nitrogen_gauge` and `air_thermometer` read within 4.5% of full scale of the truth. All other channels say "no power". A Procedure that names one of these instruments doesn't pass its check | 1.8. Three standard deviations of 1.5% | Headless mission |
| BEN-21 | The drawing is the design: inside diameters of throat, chamber and exit, chamber length and length of designs A to J, and inside diameter, barrel and length of both tanks, measured on the shapes. Then the walls and skins | At most 0.1 mm from the values and from 3.12, 3.5 and 4.5, and 0.01 mm for walls and skins | 3.11, 4.10 | Component test |
| BEN-22 | Drafts are free: 1,000 seeded edits, undos and rehearsals in a campaign with its clock paused | Every edit changes the draft, and the World's hash never changes. Every undo gives back the draft before it to the last bit. Hours charged: 0 | 1.4 | Headless mission |
| BEN-23 | In view: the Bench with the supplied article and with design E, in a window of 1280 by 720 points, at three quarters, once and twice the text size | What 2.1 calls always in view is whole, `burnout` and `tone` of design E with it: 0 cut or covered. Every other line is reached by scrolling the sheet | 2.1. GDD 8.7 | Software graphics |
| BEN-24 | The sheet answers the plan: the supplied article with the plans of the first table of 5.6 | The lines named there have the values printed, within 2%, and are past their limits. 0 other lines are | 5.6 | Component test |
| BEN-25 | The bands of the first day: the supplied article and the draft of 5.8 | Each half-width of 5.5 is the one printed, within 10%. 0 lines of the supplied article say "may pass its limit". Of the draft, `tone` does | 5.5, 5.8 | Headless mission |
| BEN-26 | A Commit waits for its band: 50 Commits to fire, each asked for within 100 ms after an edit | The band kept with each is the one from finished runs of the final draft, to the last bit: 50 of 50 | 2.2 | Headless mission |
| BEN-27 | What breaking it costs: a firing that ends in F03, one in F20 and one in F07 | `repair` takes 2, 2 and 19 days. Lost are the engine, the tank, and all three units. `refit` is charged for the second alone, and every other job as planned | 5.7 | Component test |
| BEN-28 | What is drawn is what is read: every figure, state word and reason on the drawn Bench, for the supplied article, designs B and E, and the first example of 3.7 | Each equals what the headless program reads, to the last digit shown: 0 differences | 2.11 | Software graphics |
| BEN-29 | A sensor added to a finished unit: a second `vibration` on number 8 | The unit is of a new block and keeps its serial number, wear, biography and hidden truth. All five subsystems keep their Heritage. Charged: 8 h | 1.4 | Headless mission |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/content` | BEN-04 |
| `stand/shapes` | BEN-21 |
| `stand/design` | BEN-01, 02, 03, 05, 06, 07, 09, 17, 24 |
| `stand/calendar` | BEN-27 |
| `stand/wiring` | BEN-20 |
| `stand/bands` | BEN-12, 13, 14, 15, 25 |
| `stand/why` | BEN-18, 19 |
| `stand/bench` | BEN-23 |
| `stand/game` | BEN-08, 10, 11, 16, 22, 26, 28, 29 |

What a machine can't measure is on the feel list: whether dragging a dimension feels like shaping an engine, and whether the sheet tells a newcomer which value to try next.

## 6.2 The six decision tests (GDD 2.6)

| Question | Designing an engine and a tank | Paying for a firing | What a test would teach |
|---|---|---|---|
| 1. Which noun? | Article | Site, for its workforce and queue | Record |
| 2. Prediction, Commit, finding out, hand-over | The sheet and the Lines are the prediction. The Commit is to build. The firing finds out. The block is what a Procedure is certified on | The bill is the prediction, exact by design. The Commit to fire spends it. Serves the firing | The forecast band is the prediction, and the firing shows whether it was right. Serves the choice of the next firing |
| 3. Which place? | The Bench | The Bench, and the date on the Manifest | The Bench |
| 4. Headless, and against what? | Yes, with the same functions. Engine and tank against published hardware in documents 02 and 03 (Redstone A-7 and others). Our ten designs are a second calculation, not an outside reference | Yes. The pace against the Redstone stand's record (5.7). No outside reference for single jobs | Yes. PRE-M3 has its own checks |
| 5. Help: work or outcome? | Not Help. Typing a thrust in place of a throat saves arithmetic and changes no engine | Not Help | Not Help |
| 6. Feel-review time | One moment: the first change to an engine, and what the player says it did | None | None |

## 6.3 What this document needs from others

**Procedures and the Console**

- **The supplied Procedure for a firing,** `base.static-fire`, as 5.4 describes it. Its `given` lines have the names, defaults and ranges of 5.4. It loads by `oxygen_fill` and `alcohol_fill`, moves `vent`, `gas_supply` and `feed_valve` of each tank, turns on `deluge`, starts, stops after `duration`, and watches one limit: 1.2 times the rated chamber pressure. Each row of the first table of 5.6 changes one or two of its values.
- **A place for instruments that are on no Console** (1.8): how a player looks at a gauge that hangs on a tank.
- **Which lines raise a caution** when their limit is crossed in a firing. We propose all lines of the groups "Loads and wear" and "Heat" that a reading shows.
- **How a waiver names a line:** by its id.
- **Which values of 5.4 are conditions of an Envelope.** We propose throttle, mixture, duration and tank pressures, and not the loads.

**The Record**

- For each subsystem of a draft: kept or not, and from which block. For each figure: its band, and the nearest tested block.
- The Heritage of 5.9 as the state on the first day.
- The words "unknown beyond this point" with the name of the reading that would have gone further (BEN-19).
- The biography of a unit, with its quality level, its firings, what each has used up, and sensors added later (1.4).

**Sites, logistics and the Manifest**

- The values of 5.3 and the Site's hours in 5.7 pass to that document. It may change numbers and must keep the names of jobs, or tell us.
- How a queue is ordered, whether two jobs can overlap, what a later unit of a block costs, and what a canceled build gives back.

**The campaign** ([campaign document](../campaign/README.md), 1.5, 2.2 and 2.5)

- It gives the agency four built engines on the first day, and we lean on that (5.9). It doesn't name the two tanks and their six fillings, or the six firings behind the Heritage. Those are ours until it does.
- Its minutes 7 to 15 are a second firing that fails. 5.10 says which plan does that surely.
- It keeps all families of the first day open, and so do we: nothing in 3.2 and 4.2 waits for a Study.

**The simulation**

- Every price in documents 03 and 04 comes from documents 02, 03, 10 and 15 as [pull request 32](https://github.com/XwK-P/HELIOPAUSE/pull/32) changes them. The mass of walls and pumps in large engines is still being reworked there, and our tables follow it (see the README).

**The work packages**

- Three models that these documents use belong to no package of the first playable stage: the growth of a part's mass (STR-M3), the life of a tank under pressure (STR-M13), which today is on the list of later models, and the flaws and quality levels of a unit (FLR-M6).

**The technical design**

- CON-24 tests a vehicle's `settle`. Its vehicle should have two tanks, because the results of 5.2 hang on two.

**The game design document**

- GDD 6.2 tells of a throat that burns through, and of a player who thickens the wall that same night. In a cooled engine that is the wrong cure: a thicker wall runs hotter (3.4). A thinner wall, more film cooling, another metal or less pressure is the right one. A correction needs its own pull request.

## 6.4 Later names

Not in the files, not on the Bench, and not promised. They are the names we expect a choice to grow by, so that nobody closes a door on them.

| Choice | Later names | Needed from |
|---|---|---|
| `propellants` | `lox-rp1`, `lox-lh2`, `nto-mmh` and others of document 02, each with its own range of mixture ratios | Orbit and return |
| `cycle` | `pressure-fed`, `gas-generator`, then expander and staged cycles | Orbit and return |
| `cooling` | `ablative`, `radiative` | Orbit and return |
| `injector` | `unlike`, `pintle`, `coaxial` for hydrogen | Orbit and return |
| `build` | A class made to be flown again, 1.25 times the mass and work of `conventional` | Era III |
| `pressurization` | `helium-bottle`, `heated-gas`, `own-vapor` | The first rocket |
| `construction` | `stiffened`, common domes | The first rocket |

## 6.5 Open points

- **The first figures** are guesses until somebody plays: every hour in 3.10, 4.9 and 5.7, the Site's values in 5.3, the cost of a sensor in 1.8, the 1.5% of a gauge, and the bounds of 0.5 mm, 10 mm and 12 holes in 3.7. The first playable stage is there to change them.
- **The times of 2.2,** from 5 ms to 10 s, haven't been measured on any computer.
- **Whether 48 runs fit into a second** hangs on how fast one firing can be flown, which nobody has tried.
- **Four engines on hand** are enough for about 50 firings, if the player reads `wear` as the warning that it is and lets each bearing run to its end. If players run out before the first design of their own is ready, the number of units is the first thing to change, not the physics.
- **Ten designs are checked, and most of the space isn't.** CON-24 tries 1,000 random drafts for closing, not for being right. The published engines in document 02 are the real test.

## 6.6 Sources outside the project

| Used for | Source |
|---|---|
| Pace of a stand (5.7) | [Redstone Test Stand](https://en.wikipedia.org/wiki/Redstone_Test_Stand): 362 static tests, 1953 to 1961 |
| Repair after an explosion (5.7) | [J. Johnstone on testing in the 1950s](https://enginehistory.org/Rockets/hjohnstone.shtml): "We rebuilt the facility and static fired an engine in 21 days" |
| Hours to build an engine (1.9) | [University of Maryland, vehicle costing](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L07.costing/483F24L07.costing.pdf): first unit 0.2829 m^0.662 million dollars of 2023, m in kg |
| Dollars to hours (1.9) | [200,000 dollars of the year 2000 for one person's year](https://core.ac.uk/download/357604024.pdf) |
