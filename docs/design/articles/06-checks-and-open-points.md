# 06 Checks and open points

## 6.1 Checks

An id is never used twice. The file format, `settle` and the promise that Bench and core agree have checks of their own, CON-23 to CON-25 of [technical design 06](../../tech/06-content-and-assets.md#74-checks-and-changes), and aren't repeated here. "Of the table" means within 2% of the number printed there, or one unit of its last digit if that is more.

| Check | What is measured | Pass | Source of the pass value | Where it runs |
|---|---|---|---|---|
| BEN-01 | Ten engines: every figure that `design` gives for designs A to J of 3.12 | All 30 figures of all 10 designs are those of the table, within 2% | 3.12, computed by our script with the simulation team's functions | Component test |
| BEN-02 | One change at a time: every row of 3.4, every row of 4.4 and both supplied tanks of 4.5 | All are those of the table, within 2% | 3.4, 4.4, 4.5 | Component test |
| BEN-03 | Every price is real: each number of 3.3 and 4.3 moved up and down by a tenth of its default, and each other name of each choice, one at a time, on the supplied article. A skin moves up only, because its range begins where it stands | Each move makes at least 1 of these worse: thrust, a specific impulse, dry mass, peroxide aboard, hours, the pressure an inlet needs, or the used share of a line of 5.5. 0 moves are free | Rule 2 of 1.2 | Component test |
| BEN-04 | The files hold what the tables say: values, names, ranges, steps, defaults, what they touch, channels, sensor counts and work of 3.2, 3.3, 3.8 to 3.10, 4.2, 4.3 and 4.7 to 4.9, against both family files | 0 differences, and no value, channel or entry of work that isn't in a table | Documents 03 and 04 | Component test |
| BEN-05 | The Margin Sheet of the supplied article with the plan of 5.4 | All 33 lines of 5.5 are there in the seven groups, with the values of the table within 2%. 0 lines are past a limit. The dose group is there and empty. The closest limit is `chug` | 5.5 | Component test |
| BEN-06 | What keeps its Heritage: each value of both families changed alone, and each sensor count | The subsystems that keep it are exactly those of 3.2, 3.3, 4.2 and 4.3. A changed sensor count gives a new block and keeps all. 0 differences | 1.5 | Component test |
| BEN-07 | No design: every example of 3.7, a tank 10 m wide with a relief pressure of 30 bar, an outlet of 600 mm in a tank of 1.10 m, two oxygen tanks, and a bell 1.3 m across at the exit | Each gives the reason of its row, alone or with others, and no design. The nearest value that is offered closes, and one step from it toward what was typed doesn't | 3.7, 4.6, 5.1 | Component test |
| BEN-08 | A bad design can be built: the five designs of the second table of 5.6 | Each has its line past its limit and named, the Commit takes it in the usual two actions, and a unit is built. 5 of 5 | 2.5 | Headless mission |
| BEN-09 | Typed results: the six examples of 3.6, 4.6 and 5.2. Then a held thrust of 120 kN while chamber pressure goes from 16 to 20 bar in steps of 0.1 bar | The values given there, to the step. The thrust stays within 0.1% of 120 kN at each of the 40 steps | 3.6, 4.6, 5.2. A step of the throat moves the thrust by 0.08% | Component test |
| BEN-10 | Speed of an edit: 200 scripted edits on a Minimum computer, a quarter of them drags, with a mission running at 1x. Time from the input to the frame that shows figures, sheet, bill and shifted Lines | 95% within 50 ms, none over 100 ms | 2.2 | Graphics card |
| BEN-11 | Speed of the runs: after each of 50 edits, the time until the edges of all bands shown are solid, and until their width doesn't change any more | 95% within 1 s and within 10 s. An edit during the runs never shows a band of an older draft: 0 cases | 2.2 | Graphics card |
| BEN-12 | The shifted Lines against the new runs, for each number of 3.3 and 4.3 moved by 5% of its default both ways | Centers at most 0.35 half-widths apart and widths at most 10% apart, for every trace shown at first (2.1) | The largest edits tested for PRE-M7 were 0.35 off. The 10% is ours | Headless mission |
| BEN-13 | Sheet and Lines are one: the supplied article and designs B, D and G on the stand, after the runs | The sheet's value of every line that a trace shows is the extreme of the center run, to the last bit. What `design` showed before the runs was at most 1% away, and 10 K for temperatures | 5.5 | Headless mission |
| BEN-14 | What a test would teach: the bands listed before each firing against the bands after it, for the rows of 2.6 without its fifth firing, in 20 campaigns with hardware surprises on | Listed values are those of 2.6 to 0.1 percentage points. The band after a firing is the listed one to a tenth of its width, whatever was measured | 2.6, PRE-M3 | Headless mission |
| BEN-15 | "Teaches nothing new": five firings of number 7 with the supplied plan | The words stand beside the fifth and not beside the first four. The fourth and the fifth have `wear` past its limit | 2.6. GDD 7.3, item 2 | Headless mission |
| BEN-16 | What is shown is what is charged: 100 seeded pairs of a design and a plan, each built and fired | Hours and days shown before the Commit equal those charged: 0 differences | 5.7. GDD 7.4 | Headless mission |
| BEN-17 | The bill: a firing of the supplied article, the same with another engine, a unit of engine block 1, and the first unit of design B | 727 h and 5.1 days, 847 h and 6.1 days, 4,893 h and 15.3 days, 8,942 h and 27.9 days, each within 1% | 5.7, 5.8 | Component test |
| BEN-18 | Every way to break it: each of the 12 rows of 5.6 fired in 20 campaigns, with the supplied sensors | The named failure happens in at least 1 of the 20. Whenever a part fails, the Why trace reaches the first event of the row's chain, or a flaw of that unit: 100% | GDD 3.3 | Headless mission |
| BEN-19 | A sensor that isn't there: the rows of 5.6 again, each without the first instrument it names, where that instrument can be left off | The trace says "unknown beyond this point" and names the missing reading in 100% of them. 0 links are guessed | GDD 5.10 | Headless mission |
| BEN-20 | No power: the stand's electricity goes off with the tanks pressurized | `gas_gauge` and the gauge of the nitrogen bottles still read, within 4.5% of full scale of the truth. All other channels say "no power". A Procedure that names either gauge doesn't pass its check | 1.8. Three standard deviations of 1.5% | Headless mission |
| BEN-21 | The drawing is the design: diameters of throat, chamber and exit, chamber length, length and wall of designs A to J, and diameter, barrel, length and skins of both tanks, measured on the shapes | At most 0.1 mm from the figures and values | 3.11, 4.10 | Component test |
| BEN-22 | Drafts are free: 1,000 seeded edits, undos and rehearsals in a campaign | The World's hash doesn't change. Every undo gives back the draft before it to the last bit. Hours charged: 0 | 1.4 | Headless mission |
| BEN-23 | In view: the Bench with the supplied article and with design B, in the smallest window and at three quarters, once and twice the text size | Drawing, Margin Sheet, Lines and bill are whole and don't overlap: 0 cut or covered | 2.1. GDD 8.7 | Software graphics |

**Who has to make them pass:**

| Package | Checks |
|---|---|
| `stand/design` | BEN-01, 02, 03, 05, 06, 07, 09, 17 |
| `stand/content` | BEN-04 |
| `stand/shapes` | BEN-21 |
| `stand/bench` | BEN-08, 10, 11, 22, 23 |
| `stand/bands` | BEN-12, 13, 14, 15 |
| `stand/calendar` | BEN-16 |
| `stand/why` | BEN-18, 19 |
| `stand/wiring` | BEN-20 |

What can't be measured by a machine is on the feel list: whether dragging a dimension feels like shaping an engine, and whether the sheet tells a newcomer which value to try next.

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

- The values of 5.4 are the values a stand Procedure is given. Their names, defaults and ranges are here.
- The supplied Procedure for a firing has to open and shut `vent`, `gas_supply` and `feed_valve` of each tank, load by `loaded_mass`, start, stop after `duration`, and vent. Each way to break the engine in 5.6 changes a value or leaves out one step of it.
- Which lines raise a caution when their limit is crossed in a firing. We propose all of the "Loads and wear" and "Heat" lines that a reading shows.
- How a waiver names a line: by its id.
- Which of the values of 5.4 are conditions of an Envelope. We propose throttle, mixture, duration and tank pressures, and not the loads.

**The Record**

- For each subsystem of a draft: kept or not, and from which block. For each figure: its band, and the nearest tested block.
- The Heritage of 5.9 as the state on the first day.
- The words "unknown beyond this point" with the name of the reading that would have gone further (BEN-19).
- The biography of a unit, with its quality level, its firings and what each has used up.

**Sites, logistics and the Manifest**

- 5.3 and the Site's hours in 5.7 pass to that document. It may change numbers and must keep the names of jobs, or tell us.
- How a queue is ordered, whether two jobs can overlap, what a later unit of a block costs, and what a canceled build gives back.

**The campaign**

- Four units of engine block 1 and one of each tank on the first day (5.9), and the moments of 5.10.
- Which names of 3.2 and 4.2 open with which Study. This list is for our second half.

**The simulation**

- The prices behind `build`, `damping`, `inducers`, pump speed, jacket drop, `auto` wall and hard start were agreed on 26 December 2026, and go into documents 02, 03 and 15.

**The interface direction**

- The band with a dashed edge until runs are done (2.2), the triangle for what changed (1.5), and the ten-times detail of the throat (2.3) are new marks. We follow the direction's rules for them and will follow its changes.

**The game design document**

- GDD 6.2 tells of a throat that burns through, and of a player who thickens the wall that same night. In a cooled engine that is the wrong cure: a thicker wall runs hotter (3.4). A thinner wall, more film cooling or less pressure is the right one. A correction needs its own pull request.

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
- **5 ms, 50 ms, 1 s and 10 s** haven't been measured on a Minimum computer.
- **Five starts for an expendable engine** (PRP-M11) means that a unit passes its `wear` limit at the fourth firing. That makes four units on hand go quickly. If players run out before the first design of their own is ready, the number of units is the first thing to change, not the physics.
- **Ten designs are checked, and most of the space isn't.** CON-24 tries 1,000 random drafts for closing, not for being right. The published engines in document 02 are the real test.

## 6.6 Sources outside the project

| Used for | Source |
|---|---|
| Pace of a stand (5.7) | [Redstone Test Stand](https://en.wikipedia.org/wiki/Redstone_Test_Stand): 362 static tests, 1953 to 1961 |
| Repair after an explosion (5.7) | [J. Johnstone on testing in the 1950s](https://enginehistory.org/Rockets/hjohnstone.shtml): "We rebuilt the facility and static fired an engine in 21 days" |
| Hours to build an engine (1.9) | [University of Maryland, vehicle costing](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L07.costing/483F24L07.costing.pdf): first unit 0.2829 m^0.662 million dollars of 2023, m in kg |
| Dollars to hours (1.9) | [200,000 dollars of the year 2000 for one person's year](https://core.ac.uk/download/357604024.pdf) |
