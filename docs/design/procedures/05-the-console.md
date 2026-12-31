# 5. The Console

The game lays a Console out from the channels of an article and of the stand it is mounted on. Nobody draws one. This document gives the rules, exact enough that two programs lay out the same Console. How an instrument looks is the interface direction's (its sections 2 and 4.3).

## 5.1 The cells

The window is cut into square cells, counted from its upper left corner.

> cell = the smaller of 28 pixels × (the larger of 0.75 and height of the window / 1080 × text size) and width of the window / 30

- **Text size** is the player's setting, from 0.75 to 2.
- **The window has as many cells as fit whole,** across and down. A count that misses a whole number by less than a millionth is that number.
- **There are always at least 30 cells across.** Where the width sets the cell, there are exactly 30. Where that holds the text back, in a window that is tall and narrow, the setting says so: "The text can't get larger in this window."
- **Everything stands on whole cells.** What is left over at the right and the bottom stays empty.
- **One cell is one line of text,** and the smallest target of a pointer (interface direction, section 8). A capital is 12 of 28 parts of its height. So a larger text makes larger cells and fewer of them, and the same rules lay the Console out anew.

| Window | Text size | Cells |
|---|---|---|
| 1920 × 1080 | 0.75 | 91 × 51 |
| 1920 × 1080 | 1 | 68 × 38 |
| 1920 × 1080 | 1.5 | 45 × 25 |
| 1920 × 1080 | 2 | 34 × 19 |
| 1280 × 720, the smallest window | 1 | 60 × 34 |
| 1280 × 720 | 2 | 34 × 19 |
| 1280 × 800 | 2 | 30 × 19 |
| 1280 × 1080 | 2 | 30 × 25 |

## 5.2 The regions

| Region | Where | Size in cells |
|---|---|---|
| The frame | Top row, and the two rows at the bottom for captions | 1 and 2 rows |
| Annunciators | Under the top row, over the whole width | 1 row each, 5 wide, in as many rows as they need |
| The right column | From there down to the captions | a quarter of the width, rounded down, at least 12 |
| — the gate panel | At its foot | the rows of 3.4, but it leaves 3 for the steps |
| — the steps panel | The rest above it | |
| The space for banks and strips | Left of the right column | the rest |
| — banks | At its top | 5.4 to 5.6 |
| — strips of time | Under the banks, over the whole width of the space | 3 to 6 rows each |

- **Annunciators** stand by part: oxygen tank, alcohol tank, engine, stand. Within a part they stand in the order of its rows in 5.4. Neither the Procedure nor a change by the player moves them, so each is always found at the same place. An article has one for each reading of [4.6](04-running-a-test.md#46-the-limits-at-the-stand) that a sensor serves. The supplied article has 20.
- **The gate panel** is the one of [3.4](03-commit-gates.md#34-the-panel-of-a-gate). When a test has ended, the panel of the result stands there first. Once that is closed, and until the next test, it is the panel of the starting Commit (3.2).
- **The panel of the result** (REC 1.2) takes the whole right column when a test has ended, that of the steps too, and covers no strip. Its sentences are broken into rows and never cut. The words of each choice stand beside it. Where the column is too low for that, only those of the selected one are shown, over the first rows of the space for banks and strips, on as many as they need. If it is still too low, the two controls stay at its foot, and the rest scrolls by whole rows. It stays until the player closes it with "Close", in its first row. That works once the result is kept, and is drawn until then like any other control that can't act, with the reason "Keep it or go back first." Once the result is kept, also when that happens by itself, only the two controls and their words go. A panel that stood there when the player left for the Bench, the Record or the Manifest is gone when they come back, if the result is kept by then. A result that they haven't seen yet still has its panel.
- **The gate panel and the steps panel** cut a sentence that is too wide by the rule of 3.4.
- **The steps panel** has the steps from above and "Stop the test" in its last row, or in its last two from 6 rows on. Over that stands the row "By hand" (4.3) while a control is taken. That row is kept empty when none is. The other rows are given out in this order, as far as they go: the running step, the words of a rule that tripped or of a fault, what the run waits for with its time left, the last order that was dropped, and then the other steps, those nearest to the running one first. They always stand in the order of the text, and what belongs to the running step stands under it. **At 3 rows** one is left for all this. It has the running step at its left and the time left at its right, and the words of a rule or a fault take its place until the test has ended.
- **The strips** are, in this order: chamber pressure with the Call, thrust, throat wall, and the level of each tank. That is the list of the Bench (BEN 2.1). They share one axis of time, which holds the whole firing (5.5). Its figures stand inside the last strip, along its lower edge. A strip whose reading has no sensor falls out, and the next moves up.

## 5.3 Every control beside its answer

A switch and the reading that shows it worked are neighbors (interface direction, 4.3). Which reading answers which control is part of the schema, because a family file can only name channels of its own.

| Control | Its answers, the first one decides where it stands |
|---|---|
| `{tank}.gas_setting`, `{tank}.gas_supply` | `{tank}.gas_pressure` |
| `{tank}.vent` | `{tank}.vent_position`, `{tank}.gas_pressure` |
| `oxygen.feed_valve` | `engine.oxygen_inlet`, `engine.pump_temp` |
| `alcohol.feed_valve` | `engine.fuel_inlet` |
| `engine.start`, `engine.shutdown`, `engine.throttle`, `engine.igniter_delay` | `engine.chamber_pc` |
| `engine.mixture_trim` | `engine.oxygen_flow`, `engine.fuel_flow` |
| `stand.oxygen_load`, `stand.oxygen_fill`, `stand.oxygen_drain` | `oxygen.level` |
| `stand.alcohol_load`, `stand.alcohol_fill`, `stand.alcohol_drain` | `alcohol.level` |
| `stand.deluge` | `stand.deluge_flow` |
| `stand.power` | none: every reading answers it |

The temperature of the pump shows whether the oxygen that bleeds through it cools it (2.2).

**A control stands in the bank of its first answer,** not in that of its own part. So the filling of a tank stands with the tank, and a feed valve stands at the top of the engine, where its liquid arrives. A control without an answer stands with its own part.

## 5.4 The banks

There is one bank for each part of the assembly and one for the stand. Its rows come from `[console] rows` in the family file (technical design 06, 7.1). They run from top to bottom as the liquid flows. Then the bank takes in the controls of other files that stand there because of their answer. Each goes directly before its first answer, and several before the same one in the order of 5.3. This is the result:

| Bank | Row | Channels, in order |
|---|---|---|
| each tank | 1 gas | `{tank}.gas_setting`, `{tank}.gas_supply`, `{tank}.vent`, `{tank}.vent_position`, `{tank}.gas_pressure` |
| each tank | 2 liquid | `{tank}.liquid_temp`, `stand.{liquid}_load`, `stand.{liquid}_fill`, `stand.{liquid}_drain`, `{tank}.level` |
| each tank | 3 skin | `{tank}.shell_strain` |
| engine | 1 inlets | `oxygen.feed_valve`, `engine.oxygen_inlet`, `engine.pump_temp`, `alcohol.feed_valve`, `engine.fuel_inlet` |
| engine | 2 pumps | `engine.pump_speed`, `engine.turbine_temp`, `engine.peroxide_level`, `engine.turbine_valve`, `engine.oxygen_pump_outlet`, `engine.fuel_pump_outlet` |
| engine | 3 flow | `engine.mixture_trim`, `engine.oxygen_flow`, `engine.fuel_flow`, `engine.oxygen_valve`, `engine.fuel_valve`, `engine.oxygen_manifold`, `engine.fuel_manifold` |
| engine | 4 chamber | `engine.start`, `engine.shutdown`, `engine.igniter_delay`, `engine.throttle`, `engine.chamber_pc`, `engine.vibration` |
| engine | 5 walls | `engine.throat_wall_temp`, `engine.coolant_temp`, `engine.nozzle_wall_temp` |
| stand | 1 water | `stand.deluge`, `stand.deluge_flow` |
| stand | 2 thrust | `stand.thrust`, `stand.power`, `stand.nitrogen_pressure` |
| stand | 3 outside | `stand.outside_pressure`, `stand.outside_temp` |

- **Channels that their file doesn't name** fill further rows at the end of the bank, in the order of the file, with the controls of other files already in their places. A new row begins before the widths of the faces that step 1 of 5.6 shows would add up to more than 26 cells. For this sum no face shares a column, and a reading that is put away counts as 0. So a family without the table still has a whole Console.
- **The title of a bank** names the part and its unit: "Oxygen tank 1", "Engine number 7". Its last cell at the right folds and opens the bank. Left of it stand the controls of 5.9.
- **Several parts of one family and one role,** such as eight engines, share one bank. That comes with the first vehicle that has them.

## 5.5 The faces

| Face | For | Cells | What stands where |
|---|---|---|---|
| Guarded switch | `command.guarded` | 4 × 2 | Row 1: its name. Row 2: the guard and the switch, each 2 wide. Two targets, two acts. Start and Stop of an engine are verbs, which no hand holds (4.3) |
| Switch | `command.switch` | 5 × 2 | Row 1: its name. Row 2: one target for each state, 2 wide, and the cell of the hand |
| Setting | `command.setting` | 6 × 2 | Row 1: its name and its figure, which can be typed over. Row 2: one step down, a tape over the whole range that can be dragged, one step up, and the cell of the hand |
| Gauge | A reading that is always on the Console, except a level | 6 × 4 | Row 1: its name. Below: scale, needle, planned mark, band, limits, figure |
| Level | A level that is always on the Console | 3 × 4 | Row 1: its name. Below: an upright tape with the same marks, and the figure |
| Figure | Any other reading | 5 × 2 | Row 1: its name. Row 2: its figure, and a short tape with planned mark and band |
| Annunciator | 4.6 | 5 × 1 | The name of the reading, as 4.6 has it |
| Strip of time | 5.2 | the width of the space × 3 to 6 | The Line over the whole firing (below) |
| Line | Any of these in a folded bank | 9 to 11 × 1 | At the left its name. At the right, for a reading: its figure, and under name and figure over the whole width a hatched bar for the band, 4 of 28 parts high, with a hollow stroke for the planned value and a solid one for the live one. For a setting: its figure, one step down, one step up, the cell of the hand. For a switch: its two states, 2 wide each, and the cell of the hand. For a guarded one: guard and switch, 2 wide each |

- **The cell of the hand** is empty until the control is taken. Then it carries the mark of the hand, which gives the control back (4.3).
- **Every reading has its Line,** the planned value with its band, on every face (interface direction, IFC-02). A strip shows it in time, the others for this moment. Before the go the others show the planned value of the go itself, so the bar of a tank that fills climbs toward its mark.
- **A control shows three things:** where it stands, the mark of the hand if it was taken, and the thin mark of where the run wants it (4.3).
- **A control that can't act** keeps its face, in dim ink and crossed with one stroke, and says why (4.2).
- **A reading without a valid value** shows "no reading", or "no power". The face stays.
- **While the run waits at a step,** the bracket of the steps panel also stands around every control that this step has moved, for 2 s after each order (first figure). So the player sees what the Procedure just did.

**A strip shows the whole firing on one axis, and the axis stands still.** It runs from the go to the end of the predicted trace (4.5). For the supplied firing that is from −10 s to 44 s, because its figures count from the start command: the planned one at first, and the real one once it was given (4.10). If that comes at another time than planned, the axis stands, and only its zero moves, with the figures, the Line and a Call about a time. In a text that starts no engine they count from the go.

| When | What the strip shows |
|---|---|
| Before the go | The firing ahead: the Line with its band, for the plan as it stands and tanks at their planned load, and on the first strip the Call, which can be moved there (REC 2.2). A solid mark at the left edge is the reading of this moment. Nothing is marked as outside its band yet |
| From the go on | The live trace, which grows along the Line. When a wait ends at another time than planned, the Line ahead moves along (4.5). If the test runs on past the right end, the axis becomes longer in steps of 10 s |
| When the test has ended | The same picture, now complete, with the outcome beside the Call (REC 2.4). It stays as long as the panel of the result (5.2). After that comes the next firing ahead, and the last one is on its page in the Record |

So a player reads the Line and the Call before the go, sees the live trace follow them, and has the whole firing before their eyes at the end. Wherever there is room for a strip, the starting Commit has the Line of its firing in view. A flight is too long for that, and its strips are in [9.8](09-the-cockpit.md#98-the-strips-in-flight).

**The three wordings keep the face.** What is written on it is the Working one. While an instrument is selected, one line more stands at one fixed place, over the last 3 rows of the space for banks and strips. If the instrument itself is there, it stands over the first 3. For an instrument set to Plain this is its Plain sentence, for one set to Raw its Raw line, and for one set to Working its full name, its figure, and the figures of plan and band. The control that changes the wording stands beside it. It moves nothing, and it goes with the selection.

**A name must fit its face.** The names of BEN are for sentences, and some are longer than a face. So each channel has a short name too, which stands on its face and on its line. The bank says which part it is, so the name doesn't repeat it:

| Channel | On its face |
|---|---|
| `{tank}.gas_setting` | Gas setting |
| `{tank}.gas_supply` | Gas supply |
| `{tank}.vent` | Vent |
| `{tank}.vent_position` | Vent position |
| `{tank}.gas_pressure` | Gas pressure |
| `{tank}.liquid_temp` | Liquid temp. |
| `stand.oxygen_load`, `stand.alcohol_load` | Load |
| `stand.oxygen_fill`, `stand.alcohol_fill` | Fill |
| `stand.oxygen_drain`, `stand.alcohol_drain` | Drain |
| `{tank}.level` | Level |
| `{tank}.shell_strain` | Barrel strain |
| `oxygen.feed_valve` | Oxygen feed |
| `alcohol.feed_valve` | Alcohol feed |
| `engine.oxygen_inlet` | Oxygen inlet |
| `engine.fuel_inlet` | Alcohol inlet |
| `engine.pump_temp` | Pump metal |
| `engine.pump_speed` | Pump speed |
| `engine.turbine_temp` | Turbine inlet |
| `engine.peroxide_level` | Peroxide |
| `engine.turbine_valve` | Turbine valve |
| `engine.oxygen_pump_outlet` | Oxygen outlet |
| `engine.fuel_pump_outlet` | Alcohol outlet |
| `engine.mixture_trim` | Mixture |
| `engine.oxygen_flow` | Oxygen flow |
| `engine.fuel_flow` | Alcohol flow |
| `engine.oxygen_valve` | Oxygen valve |
| `engine.fuel_valve` | Alcohol valve |
| `engine.oxygen_manifold` | Oxygen injector |
| `engine.fuel_manifold` | Alcohol injector |
| `engine.start` | Start |
| `engine.shutdown` | Stop |
| `engine.igniter_delay` | Igniter |
| `engine.throttle` | Throttle |
| `engine.chamber_pc` | Chamber |
| `engine.vibration` | Vibration |
| `engine.throat_wall_temp` | Throat wall |
| `engine.coolant_temp` | Coolant |
| `engine.nozzle_wall_temp` | Nozzle wall |
| `stand.deluge` | Water |
| `stand.deluge_flow` | Water flow |
| `stand.thrust` | Thrust |
| `stand.power` | Power |
| `stand.nitrogen_pressure` | Nitrogen |
| `stand.outside_pressure` | Air pressure |
| `stand.outside_temp` | Air temp. |

- **It fits** if the name with 4 pixels before and 4 behind it is no wider than its row, at 28 pixels a cell and capitals 12 pixels high, in the face of the game's small lettering (`crates/helio-ui/fonts`). In a line and on a setting the figure counts too, with 8 pixels between the two.
- **A face is one cell wider than its table says** where its name needs it, such as a level called "Oxygen left". No name of the first stand does.
- **A translation has to fit as well.** The check of the content measures every short name in every language that is shipped, and one that is too wide even so is an error with the channel's name.

## 5.6 How it is put together

A program does this, in this order. The numbers of the steps are used by the checks.

**In a bank that is open:**

1. **It shows** every control, every reading that is always there, every answer (5.3) and every reading with a caution or warning (4.6), as far as a sensor is fitted. All other readings are put away and can be brought back (5.8).
2. **The title** takes the first row of cells, over the width of its bank. Under it follow the rows of 5.4. A row with nothing to show is left out.
3. **A row is as high as its highest face.** Its faces stand from left to right in order. In a row that is 4 high, the faces of height 2 are taken in pairs from the left: two that follow each other share a column, the first above the second. The column is as wide as the wider one, and each face keeps its own size. One that is left over stands alone at the top of its column.
4. **The bank is as wide as its widest row,** and at least 9 cells.

**The banks:**

5. **Banks of one family make one group:** the two tanks, the engine, the stand. The order of the groups is that in which the text first moves a control that stands in them, `on abort` left out. What it never moves comes last. For the supplied firing: tanks, engine, stand. Each group gets a column, from left to right, with its banks one above the other in the same order.
6. **If the columns are together wider than the space,** the last one goes under the shortest other one, the leftmost among equals. That is repeated until they fit or one is left.
7. **They fit** if together they are no wider than the space, and if the highest leaves 3 rows for a strip. If they don't, one group is folded, and step 6 starts again from one column for each group. Folded is first a group that wouldn't fit even alone, then one without a guarded control, then the others, always from left to right.
8. **A folded bank** has its title and one line for each guarded control and each channel that is always on the Console. It is 11 cells wide.
9. **If all are folded and it still doesn't fit,** the titles and lines of all banks become one list, in the same order. It has as many columns as the space holds with 9 cells each, and each is as wide as the space allows, up to 11. They are filled from the left, all to the same height, which is the least that holds the list. The last one takes the rest. Where a bank goes on in the next column, its title stands there again, also if it was the last thing in the column before. The strips go if there is no room for them.
10. **If the list is too high too,** it scrolls by whole rows, and its guarded controls stay in view at its head, each with its title. No article that goes on the first stand needs this.

**The strips** take the rows that are left under the highest column of banks: as many of the list as fit with 3 rows each, all equally high and at most 6.

The supplied article, by the script:

| Window, text | Cells | Folded | Strips | Rows of the steps panel |
|---|---|---|---|---|
| 1920 × 1080, 0.75 | 91 × 51 | none | 5 of 5 rows | 34 |
| 1920 × 1080, 1 | 68 × 38 | none | 4 of 3 rows | 21 |
| 1920 × 1080, 1.5 | 45 × 25 | all | 1 of 5 rows | 7 |
| 1920 × 1080, 2 | 34 × 19 | all, one list | none | 3 |
| 1280 × 720, 1 | 60 × 34 | none | 3 of 3 rows | 17 |
| 1280 × 720, 2 | 34 × 19 | all, one list | none | 3 |
| 1280 × 800, 2 | 30 × 19 | all, one list | none | 3 |
| 1280 × 1080, 2 | 30 × 25 | all, one list | 2 of 3 rows | 6 |

At twice the text on the smallest window everything that must be there is in view at once: 6 controls and readings of each tank, 5 of the engine, 2 of the stand, 20 annunciators, every limit of the gate, and the running step with "Stop the test".

**One step closer** (interface direction, "Step in") shows one bank alone in the space of all banks and strips, open, with every reading of the part. An instrument that the player has moved stands in the bank it was moved to, and one that was put away is shown there too. Its guarded controls stand under the title in a row of their own, and are left out below. A row that is wider than the space is first put into the columns of step 3, and then broken before the column that doesn't fit. If the bank is too high, all but the title and the row of the guarded controls scrolls by whole rows.

**Two steps closer** shows one instrument alone in the same space: its face at the upper left in its own size, its Raw line in the last 3 rows, and its strip over the whole width in all rows between.

In both, annunciators, gate and steps stay where they are, and one action leads back.

## 5.7 When it changes

- **It is laid out** when an article or another Procedure comes onto the Console, when the window or the text size changes, when the player changes something (5.8), and at the starting Commit, when the gate panel takes the place of the panel of 3.2.
- **Nothing on it moves by itself while a test runs.** A sensor that is lost keeps its face. A caution lights an annunciator and brings nothing forward. An open gate fills a panel that was there before.
- **The same article, text, window and changes give the same Console,** to the cell. The layout is a list of names and rectangles, so a program can read it without a screen.

## 5.8 What the player may change

| The player may | From |
|---|---|
| Fold and open a bank. One that the player folded is folded before step 6, at every size. One that the player opened is folded last: step 7 first folds the banks that the player hasn't opened, group by group, and then the opened ones, one bank at a time from left to right. If it ends folded all the same, its title row says so: "No room here", and one step closer shows it | the Stand |
| Choose the wording of an instrument: Plain, Working, Raw | the Stand |
| Put a reading away and bring one back. A control can't be put away | the Stand |
| Move an instrument to another place, row or bank | the Stand |
| Choose the strips and their order. Chamber pressure can't be taken off the list | the Stand |
| Make a bank of their own, name it, and place it among the columns | the Seat |
| Give an instrument another size: line, its own, or large, which is one and a half times each way, rounded up to whole cells | the Seat |
| Put everything back as it was, in one act | the Stand |

**The player may not** take away a guarded control or a channel that is always on the Console, move or change the annunciators, or change the steps and gate panels (interface direction, 4.3). A program that is asked to does nothing and says why. Folding is no way around it, because a folded bank keeps those lines.

**A change is kept as what it means and not as a place on the screen:**

```toml
# the Console of one assembly, kept with its draft
strips = ["engine.chamber_pc", "engine.pump_speed", "oxygen.level"]

[[bank]]
id     = "stand"
folded = true

[[instrument]]
channel = "engine.vibration"
bank    = "engine"
row     = 5
place   = 1

[[instrument]]
channel = "engine.oxygen_pump_outlet"
away    = false
wording = "plain"
```

- **It is applied to the table of 5.4,** in the order of the file, and then steps 1 to 10 run. So a change made on a large screen holds on a small one.
- **To move an instrument** it is first taken out of its row, then put in at its `place`, counted over all channels of the row, shown or not. A place after the last means last. A `row` after the last makes a new one at the end. Both count from 1, like the rows of 5.4.
- **A bank of the player's own** is a `[[bank]]` whose id begins with `own.`, with a `name` and with `after`, the id of the bank that it stands behind. Without `after` it is the first. It is a group of its own for steps 5 to 7, and instruments come into it by their `bank`.
- **The size of an instrument** is its field `size`: `line`, `face` for its own, or `large`.
- **An entry may leave out** what it doesn't change. Of two entries for one instrument the later one counts, field by field.
- **It belongs to the draft of the assembly** and goes along into its blocks. It is no part of what makes a block: changing it makes no new block and touches no Heritage.
- **A change whose channel isn't there** is kept and does nothing. One line says so when the Console is laid out: "One change has no instrument on this article: vibration." When the sensor is back, so is the change.
- **An entry that can't be carried out** does nothing, whatever stands in the file: an unknown bank, a row or a place 0, a strip of a channel that isn't there. A strip that stands in the list twice counts where it stands first.
- **A channel the changes don't name** stands where the rules put it.

## 5.9 Instruments that are on no Console

A gauge that hangs on a tank has no wire (BEN 1.8). So the Console can't show it, and it isn't left out silently either:

- **In the title row of its bank** stands one control for each, at the right. On the first stand there are four: "Gauge" with each tank, and with the stand "Bottles" for the nitrogen and "Air" for the thermometer on the wall. They stand in this order, and the last one touches the cell that folds the bank. "Gauge" and "Air" are 2 cells wide, "Bottles" is 3. In the list of step 9 they stand only at the first title of their bank.
- **It moves the view** out to the stand and up to the gauge, and one action leads back. The Console goes on meanwhile. What the hand has taken stays taken (4.3), and an alert says if something needs the player.
- **There it can be held up** like any instrument: flat on the screen, at the text size of the player, in three wordings. The figure is what an eye reads: a whole division, and a scale has 50 of them. Its error is that of BEN 1.8, 1.5% of the full scale.
- **It has no Line, no strip and no annunciator,** and no Procedure can read it. When the Record cites it, it counts as seen (REC 4.4).
- **It works without power,** in every state of a test, and while the game is paused.

That is its use. When a sensor and its gauge disagree, or the power is gone, the player goes and looks.
