# 01 Articles

Rules that hold for every family, from an engine to a crew cabin. The engine and the tank ([03](03-liquid-engine.md), [04](04-tank.md)) are the first to follow them.

## 1.1 Words

| Word | Meaning | Where it is defined |
|---|---|---|
| **Article** | Anything engineered | GDD 2.3 |
| **Family** | A set of design rules with a list of values to choose | GDD 2.3 |
| **Value** | One number or one choice of a design. In files a *parameter* | here |
| **Figure** | A number the calculation works out from the values | [Technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation) |
| **Draft** | A design that can still change | Technical design 06, 7.2 |
| **Block** | A design that can't change any more. Its number counts up in its family | GDD 2.3 |
| **Unit** | One built Article with a serial number, a hidden truth of its own, wear and a biography | GDD 2.3 |
| **Likeness** | How much of what was learned about one design holds for another: 1 for the same design, 0 for one with nothing in common. In document 15 the correlation $\rho$ | [PRE-M1](../../simulation/15-prediction-and-explanation.md) |
| **Subsystem** | A part of a family that keeps or loses Heritage as a whole | 1.5 |
| **Assembly** | An Article made of Articles, such as an engine with its tanks | GDD 2.3. In files a *vehicle* |
| **Plan** | The values a firing or flight is given | Procedures. For the stand, 5.4 |
| **Line** | On the Margin Sheet, one figure with its band and its limit. The Line on an instrument (GDD 5.3) is always written with a capital | 1.6 |

The words on screen are Article, block, unit, serial number and Margin Sheet, and the names in the "Shown as" columns, which stand in the text pack under the ids of the family and the value. "Parameter", "schema", "likeness" and "vehicle draft" stay in files.

## 1.2 What may be a value

A family offers a value only if all five hold. They keep a family short, and keep out wishes that nothing in the simulation answers.

1. **The simulation uses it.** Something the player can see or lose is computed from it, by a named model.
2. **It has a price both ways.** From a sound design, turning it up costs something and turning it down costs something. A value that is best at one end is a rule, and the family fixes it.
3. **It is a thing.** One sentence says what it is in the metal: a diameter, a thickness, a speed. A "quality" or "technology level" isn't one. How carefully a unit is built belongs to the order to build it (1.7).
4. **It isn't said already.** No two values set the same thing. Whatever follows from others is a figure.
5. **Its range is the model's.** The range ends where a table or a formula ends, not where a design stops being wise. Whether a design is wise is what the Margin Sheet is for.

A price may lie elsewhere than on the stand. The Bench then says where: "costs mass, which only a rocket feels".

A choice with a single name today is still a value of the block, so a later name changes no old block. The Bench shows it as text, not as a menu, and says nothing about names to come.

## 1.3 Setting values

How values, steps, `auto` and held results are stored is in [technical design 06, 7.1 to 7.3](../../tech/06-content-and-assets.md#71-family-files). For the player it comes to this:

- **Drag it or type it** (interface direction 4.2). A drag moves by whole steps. A typed number is rounded to the nearest step, and the rounded one is shown.
- **Or step it.** With the focus on a value, two inputs move it down and up by one step, and two more set the stride to 1, 10, 100 or 1,000 steps. A dimension can be picked up with one input and put down with another. So a gamepad reaches every value, and no button has to be held (interface direction, section 8).
- **A number typed outside the range** isn't taken. The Bench says where the range ends and why: "Our tables end at 400 bar." For a skin it is "This is the thinnest sheet that can be welded" or "The mill rolls 20 mm at most".
- **`auto`** stands where the calculation can size a part, such as the skin of a tank. The schema lists these numbers: `wall_thickness` for an engine, `barrel_skin` and `dome_skin` for a tank, `skin` for a section of the hull, `rated_mass` for a bus and `rated_pressure` for a solid motor. The Bench shows the number that `auto` gives and the rule behind it. Typing a number replaces it, and one action brings it back.
- **A result can be typed too,** where the family lists it (3.6, 4.6, 5.2), and can be held while other values change.
- **Changing a choice** may move a number to a new default, because its range depends on the choice. The Bench names every number that moved, and one undo brings all of them back.
- **Undo** goes back through every edit of the draft in this sitting, without limit.

## 1.4 From a draft to a unit

| Step | What starts it | What it costs | What can be undone |
|---|---|---|---|
| A new draft | Changing any value of a block on the Bench, or copying a block, or opening a design shared as text | Nothing | Everything |
| Editing | Any edit | Nothing. An edit is not a Command | Everything |
| Rehearsing | Taking the draft to the Simulator (GDD 5.8) | Nothing. It doesn't make a block | Everything |
| **A new block** | The Commit to build a unit, a certification or published Commitment that names the draft, or the Commit to change the sensors of a finished unit | Workforce time for the unit, or for its sensors | Only by a rewind to before the Commit |
| A new unit | The same Commit, or a later one for the same block | Workforce time | The same |

**When does a change start a new block?** Always, if any value, the number of any sensor or a figure that it keeps from its vehicle ([7.4](07-vehicles.md#74-what-a-part-is-given-by-its-vehicle)) differs from the block it came from. There is no change too small to count. Two drafts with the same values, sensors and kept figures are the same block, whoever drew them and in whatever order. The name, notes, held results and the plan of a firing don't count.

**What a block is called.** The player may name a draft, and the block keeps the name: "Kestrel, block 3". Without a name it is called by its family: "Liquid engine, block 3". The number counts up in the family. So the oxygen tank is block 1 and the alcohol tank block 2 of the same family. After a rewind (GDD 5.12) the count goes on from where it stood at that time.

**A unit adds its serial number,** which counts up in the family too and never changes: "Kestrel, block 3, number 11". Numbers 7 to 10 are on hand on the first day (5.9), so the first engine a player builds is number 11, whatever its block.

**Sensors are the one thing that changes on a finished unit.** At the Stand, a sensor can be fitted to a unit or taken off it for the 8 hours it costs when built (1.8). That is the job `fit_sensor` (5.7). The unit then belongs to the block with that number of sensors, a new one if it doesn't exist yet. It keeps its serial number, its wear, its biography and its hidden truth. So a player whose Why trace ended at a missing reading can add that reading to the next engine on hand, and doesn't wait two weeks for a new one. Every other change needs a new unit.

**An assembly** has a block of its own that names the blocks of its parts. Its unit is put together from units, and its serial number is a list of theirs until a later document gives vehicles names. On the stand no work belongs to it but mounting.

## 1.5 Which subsystems keep their Heritage

Each family lists its subsystems, and for each value the subsystems it touches. The lists for engine and tank are in 3.1 to 3.3 and 4.1 to 4.3.

- **A subsystem keeps its Heritage** if no value that touches it has changed. A value that `auto` has changed counts like one that the player changed.
- **A subsystem that was touched** starts from what its tested relatives give it: up to eight tested blocks of the family, each counted by its likeness (PRE-M1). A block that was never tested gives nothing. The likeness is computed from the values, by the variables that document 10 lists for each part (FLR-M5). The player reads a word for the closest relative: "near" from 0.9 up, "some way" from 0.6 to 0.9, "far" below 0.6. For an engine of 16 bar, one of 17 bar is near. One of 20 bar is some way off, except its nozzle, which is still near because its thrust doesn't count.
- **Another name in a choice,** such as another metal or another kind of damping, counts as one whole step away and leaves a likeness of 0.61 at most. A number that document 10 doesn't list, such as a wall thickness, counts by how much it changed: a tenth more keeps 0.98. One choice is listed there: `build` counts for the pumps by its mass factor, which leaves 0.64 from `sturdy` to `conventional` and 0.09 from `sturdy` to `light`.
- **Bands go by the figure, not by the subsystem.** Each uncertain quantity reads its own values (PRE-M1). An engine with a new bell keeps what its firings taught about combustion. Metals teach nothing about each other. So another metal in a tank starts with the widest band for its strength, and another wall metal in an engine with the widest band for the heat into the wall: that is `throat-wall`, `burnout`, `coolant-outlet` and `wall-strength`. Thrust, specific impulse and tone keep theirs.
- **Sensors touch nothing.** A block that differs only in sensors is a new block. All its subsystems keep their Heritage, and its bands stay as they are. Its Envelopes and certifications don't come along, so its next run needs a waiver or is a first (GDD 5.11). The Bench says so before the sensor is fitted.
- **Hidden flaws of a design** sit in one subsystem each. An untouched subsystem keeps its flaws with its Heritage, found or not. A touched one loses some and gets about as many new ones. It keeps 89% of them at a likeness of 0.98, 73% at 0.88 and half at 0.61 (FLR-M5). The same drawing always has the same flaws, so nobody gets rid of one by drawing the part anew. Only a flaw that a test has found and a redesign has fixed is gone for good (FLR-M13). That is a reason to leave a proven part alone, and a reason to test it again when it fails.

What Heritage holds and how it is shown is for the Record document. The Bench needs two things from it: for each subsystem, whether it is kept, and for each figure the band.

**While the player edits,** the drawing marks each touched subsystem with a small triangle, the revision mark of engineering drawings, and the word "changed". The sheet's head counts them: "Chamber and cooling changed, 3 of 5 kept from block 1".

## 1.6 The Margin Sheet

Every Article has one, from the first draft on. It is always in view beside the drawing (interface direction 4.2).

**Seven groups,** always in the order of GDD 2.3: mass, propellant, power, heat, consumables, dose, wear. The last is headed "Loads and wear" and holds every load that can break a part as well as the life it has used. A group without lines stays in place and says "none on this stand", so the sheet looks the same for a tank and for a starship.

**A line has seven parts:**

| Part | Rule |
|---|---|
| Id | One short word that never changes, such as `throat-wall`. Traces, waivers and certifications refer to it |
| Name | From the text pack, in three wordings (interface direction 3.1) |
| Value | The center of the prediction for the worst moment of the plan, looked for where the line is judged (5.5) |
| Band | The 99% band: the hatched part of the bar, and in figures a range, "810 to 870 K" (interface direction 2.1). These documents write ± and half the width instead, because it is shorter. See below for lines without one |
| Limit | One number, or the word "none" and why. Asked, the line says in words where the limit comes from |
| Bar | How much of the limit is used, full scale 125%. The limit is the bar with short strokes of the interface direction, at the same place on every line. The bar is hollow, because a filled one means a measurement |
| Answer | Asked what it is, a line says one sentence and names the values that move it, the strongest first |

**Three states of a line,** told apart by the drawing and by a word, never by color alone:

| State | When | Word | Drawing |
|---|---|---|---|
| Within | The whole band is on the good side of the limit | none | The hatching ends before the limit |
| Close | The center is within, the band reaches past the limit | "may pass its limit" | The hatching runs across the limit |
| Past | The center is past the limit | "past its limit" | What lies beyond the limit is outlined twice. Past 125% it ends in an open arrow, with the share as a figure |

- **Not every line has a band.** A line that is counted and not predicted, such as the electric power of the sensors, shows its value alone. A predicted line whose uncertainty nobody has described yet shows "no prediction band yet" (PRE-M2). Both can only be within or past. A band of zero width is never drawn.
- **A margin is the distance left to the limit,** in the unit of the line (GDD 2.3). The share of the limit that is used serves only to compare lines of different kinds.
- **The head of the sheet names one line,** the closest limit, in one sentence with a number. Each schema says which lines may be named (5.5).
- **The head also says whose bands these are:** "Number 7, fired once", "The next engine of block 1, never fired" or "The first engine of a new block" ([2.1](02-the-bench.md#21-what-is-on-it)).
- **The status of the family** stands at the head too, and wherever the family is named (GDD 6.7), in words that don't sound like a fact about this design: "Engines of this family: flown".
- **Beside each value stands the change** from the block the draft came from: "980 K, +140". No change, no figure.
- **Two small solid strokes on the bar** show how far the present values of a subsystem have been pushed in tests: "held" and "failed at", each with its unit and its test ([REC 6.4](../record/06-heritage.md#64-how-far-has-it-been-pushed)). They are readings. They move no band and close no Commit, and where nothing was read there are none.
- **Figures are rounded to their band** (interface direction 2.3). The tables of these documents print more digits, for the tests.
- **No line is a chance.** No percentage of success, reliability figure, grade or score may appear on the sheet, or in the words a line says when asked (GDD 5.6). Where a limit was set by a chance, as for `tone`, the words name what happens past it and not how often. A hidden flaw or a unit's own strength is never on it either, because the agency doesn't know them. The sheet says "times the strength of this unit" where that decides.
- **An assembly has one sheet.** It holds the lines of its parts and its own: what is summed over all parts, and what the Site limits. A line's full id is the names of the parts, joined with dots, then the line: `engine.throat-wall`, and in a rocket one day `stage1.engine.throat-wall`.
- **Some lines need another part, a plan or a Site,** such as what is left in a tank after a firing. They belong to the part they are about, and are absent when what they need is absent. Absent is never zero.
- **A family's schema fixes its lines** and their limits. A mod can add a family but not a line, because every line is computed.

Limits on the sheet also decide what can be certified, delegated and waived (GDD 7.3, items 4, 6, 7 and 8). So a limit is where trouble begins, not where the part breaks: 1.2 times rated pressure for a chamber that bursts at 1.8.

## 1.7 Building with care

How carefully a unit is built is the quality level of its order, A to D of FLR-M6, and not a value of its block. A costs 1.6 times the hours, B 1.2, C 1.0 and D 0.8, and each leaves its own share of defects. The factor holds for the hours of the unit, `assembly` included. It doesn't touch the hours for drawings and tools (1.9). The Bench asks for the level at the Commit to build, with C as the default, and shows hours and days for all four. It says in words what a level does, never as a chance:

| Level | Words |
|---|---|
| A | Every weld is X-rayed, and every part is tested alone. |
| B | Every weld is X-rayed. |
| C | Every weld is looked over, and samples are X-rayed. |
| D | Every weld is looked over, and no more. |

Two units of one block may have different levels. Their Heritage is the same block's, because the design is.

## 1.8 Controls, readings and power

A family lists its channels, and the Console is generated from them ([technical design 06](../../tech/06-content-and-assets.md)). Three rules belong here.

**A sensor is something the player buys.**

| It costs | How much |
|---|---|
| Mass | 0.2 kg with its wire, on the line `instruments` |
| Power | 5 W, on the line `electric-power` |
| Work | 8 hours when built or fitted later, 4 before each firing, 2 after it |
| Trouble | A sensor can fail and mislead. One of ten on an engine does in 0.1% of firings of 30 s (FLR-M12) |

First figures, except the last. In return it narrows bands and buys links of the Why trace (GDD 5.10). A second sensor of the same kind settles which of two readings is wrong only together with other channels, a third by itself.

**Kinds of channel.** `command.guarded`, `command.switch`, `command.setting`, `measure.pressure`, `measure.temperature`, `measure.flow`, `measure.rotation`, `measure.vibration`, `measure.level`, `measure.position`, `measure.force`, `measure.strain`. Each has one dimension ([technical design 06, 7.1](../../tech/06-content-and-assets.md#71-family-files)). The parts that fly need more ([6.3](06-checks-and-open-points.md#63-what-this-document-needs-from-others)).

**The words of a family** stand in the text pack (`packs/base/text/stand`) and not in its file. Beside the names of its parts, values and lines each family brings:

| For | Words | Example |
|---|---|---|
| Each control, for a switch each of its states | One for the order, and one for what was done | "Open the vent of the oxygen tank", "the oxygen tank's vent was opened" |
| Each value of a design | One phrase, with a place for the number or the name | "a wall of steel", "injector holes of 2.5 mm" |
| Each channel | A name short enough for its face | "Vent position" |

A line of a Procedure and a line of a Why trace are made from these (Procedures 1.2 and 5.5, [REC 4.6](../record/04-the-why-trace.md#46-the-sentences)).

**The rows on the Console** are `[console] rows` in the files of engine, tank and stand. They are those of [Procedures 5.4](../procedures/05-the-console.md#54-the-banks), without the controls that stand there from another file.

**Instruments without power.** An instrument works without power only if the quantity itself moves the needle, with no wire between. At the Stand there are three kinds of channel for them:

| Instrument | Moved by | Channel | Full scale |
|---|---|---|---|
| Tube gauge for pressure | The gas straightens a bent tube | `gas_gauge` on each tank, `nitrogen_gauge` on the stand's bottles | 1.5 times the relief pressure; 250 bar |
| Dial thermometer | A strip of two metals bends | `air_thermometer` on the stand, for outside air | 330 K |

- **It is read where it hangs.** A camera, a crew member beside it, or the player walking the camera there can read it. No wire leads away. So it isn't on a Console, a Procedure can't read it, and it draws no strip of time ([technical design 06, 7.1](../../tech/06-content-and-assets.md#71-family-files)).
- **It is coarse:** 1.5% of the full scale above, one standard deviation (first figure).
- **It costs nothing** on the sheet and in work, and a tank has one unless the player takes it off.
- **Everything else is dead without power,** a level by float with a remote dial included. It shows nothing and says "no power" (interface direction 4.3). Its last reading is not left on the dial.
- **No order acts without power,** by hand or by Procedure, except that of the hand on the power switch itself. The valves of the tanks and of the stand stay where they are. Those of an engine shut (3.8).
- **The clock in the blockhouse** runs on a spring. It is part of the room and not a channel.
- **A cockpit** adds an altimeter, a gauge for cabin pressure, a hand compass and a wrist watch ([9.4](09-spacecraft-families.md#94-capsule)).

## 1.9 Work

All work is paid in hours of labor (GDD 7.4), and the Bench shows it before the Commit. The hours of a design stand in its family file, in four tables:

| Table | Charged | Engine | Tank |
|---|---|---|---|
| `[work.build]` | For each unit, when it is built | 3.10 | 4.9 |
| `[work.mount]` | When the part goes onto the stand | 3.10 | 4.9 |
| `[work.firing]` | Before every firing | 3.10 | 4.9 |
| `[work.turnaround]` | After every firing | 3.10 | 4.9 |

**From hours to days.** An entry adds its hours to the job of the same name, together with the hours of the other parts and of the Site (5.7). A job then takes its hours divided by what its crew works in a day, and not less than the shortest time the Site gives for it. Jobs on the stand follow one another. A build is one job, `build`, in the assembly building: all entries of `[work.build]` with the drawings and tools. With a second bay the parts of a vehicle are built side by side, each in the bay that is free first (SIT 5.4). The vehicle is ready with the last of them, and that is the day the Bench shows.

**The first unit of a block costs more.** It pays for new drawings and tools: 0.8 times the hours that every changed subsystem takes in the new block, compared with the nearest block that has been built. "Nearest" is the block that leaves the fewest hours to pay. On the supplied engine, holes of 2.5 mm change the chamber alone and add 1,082 hours to an engine of 5,365. A chamber pressure of 20 bar changes everything and adds 3,721 to 5,220. Assembly changes in no block, so it is never in this sum.

**Hours are few on purpose.** [A cost relation for engines](https://spacecraft.ssl.umd.edu/academics/483F24/483F24L07.costing/483F24L07.costing.pdf) gives some 10 million dollars of 2023 for the first engine of this mass, which is 6 million dollars of the year 2000. At [200,000 dollars for a year of one person's work](https://core.ac.uk/download/357604024.pdf) and 1,800 hours a year, that is about 50,000 hours. We count a tenth: the hours that hold up the calendar. The rest is done by an agency that the game never shows.

**What is not here:** how many people a Site has, whether the workforce on Earth is one pool or held per Site (we give each Site crews of its own), how it grows, how a longer queue than that of 5.7 is ordered, whether the tenth unit is cheaper than the first, and what a canceled order gives back. The Sites document decides these (GDD 14.4). It may change the first figures of 5.3 and must keep the names of the jobs.

A price may depend on values, on calculated figures and on the plan. It may never depend on what the agency believes or on the hidden truth, because a price would then give away a flaw.
