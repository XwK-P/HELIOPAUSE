# 5. The Console

The game lays a Console out from the channels of an article and of the stand it is mounted on. Nobody draws one. This document gives the rules, exact enough that two programs lay out the same Console. How an instrument looks is the interface direction's (its sections 2 and 4.3).

## 5.1 The cells

The window is cut into square cells, counted from its upper left corner.

> cell = 28 pixels × the larger of 0.75 and (height of the window / 1080) × text size

- **Text size** is the player's setting, from 0.75 to 2.
- **Everything stands on whole cells.** What is left over at the right and the bottom stays empty.
- **One cell is one line of text** at 12 of 28 parts of its height, and the smallest target of a pointer (interface direction, section 8). So a larger text makes larger cells and fewer of them, and the same rules lay the Console out anew.

| Window | Text size | Cells |
|---|---|---|
| 1920 × 1080 | 0.75 | 91 × 51 |
| 1920 × 1080 | 1 | 68 × 38 |
| 1920 × 1080 | 1.5 | 45 × 25 |
| 1920 × 1080 | 2 | 34 × 19 |
| 1280 × 720, the smallest window | 1 | 60 × 34 |
| 1280 × 720 | 2 | 34 × 19 |

## 5.2 The regions

| Region | Where | Size in cells |
|---|---|---|
| The frame | Top row, and the two rows at the bottom for captions | 1 and 2 rows |
| Annunciators | Under the top row, over the whole width | 1 row each, 5 wide, in as many rows as they need |
| The right column | From there down to the captions | a quarter of the width, at least 12 |
| — the gate panel | At its foot | 9 rows and one for each limit, but it leaves 2 for the steps |
| — the steps panel | The rest above it | |
| Banks | Left of the right column, from the top | 5.4 to 5.6 |
| Strips of time | Under the banks, over their whole width | 3 to 6 rows each |

- **Annunciators** stand in the order of the banks, and within a bank in the order of its rows. An article has one for each reading of [4.6](04-running-a-test.md#46-the-limits-at-the-stand) that a sensor serves. The supplied article has 20.
- **The gate panel** is the one of [3.4](03-commit-gates.md#34-the-panel-of-a-gate): one row each for the title, what happens next and the way out, two for what it spends, two for the Call, two for the answer, and one for each limit. In a low window the rows that stand twice shrink to one. If the limits still don't fit, those that read no go come first, and the last row counts the rest: "4 more are go".
- **The steps panel** has the steps from above, two rows for "Stop the test" at its foot, and "Give everything back" over it when it is needed. If the steps don't fit, those around the running one stay. At 2 rows it holds the running step and "Stop the test".
- **The strips** are, in this order: chamber pressure with the Call, thrust, throat wall, and the level of each tank. That is the list of the Bench (BEN 2.1). They share one axis of time, which is drawn under the last one. A strip whose reading has no sensor falls out, and the next moves up.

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

**A control stands in the bank of its first answer,** not in that of its own part. So the filling of a tank stands with the tank, and a feed valve stands at the top of the engine, where its liquid arrives.

## 5.4 The banks

There is one bank for each part of the assembly and one for the stand. Its rows come from `[console] rows` in the family file (technical design 06, 7.1). They run from top to bottom as the liquid flows. After the names of its own file, a bank takes in the controls that stand there because of their answer: they come first in the row of that answer.

| Bank | Row | Channels, in order |
|---|---|---|
| each tank | 1 gas | `{tank}.gas_setting`, `{tank}.gas_supply`, `{tank}.vent`, `{tank}.vent_position`, `{tank}.gas_pressure` |
| each tank | 2 liquid | `stand.{liquid}_load`, `stand.{liquid}_fill`, `stand.{liquid}_drain`, `{tank}.liquid_temp`, `{tank}.level` |
| each tank | 3 skin | `{tank}.shell_strain` |
| engine | 1 inlets | `oxygen.feed_valve`, `engine.oxygen_inlet`, `engine.pump_temp`, `alcohol.feed_valve`, `engine.fuel_inlet` |
| engine | 2 pumps | `engine.pump_speed`, `engine.turbine_temp`, `engine.peroxide_level`, `engine.turbine_valve`, `engine.oxygen_pump_outlet`, `engine.fuel_pump_outlet` |
| engine | 3 flow | `engine.mixture_trim`, `engine.oxygen_flow`, `engine.fuel_flow`, `engine.oxygen_valve`, `engine.fuel_valve`, `engine.oxygen_manifold`, `engine.fuel_manifold` |
| engine | 4 chamber | `engine.start`, `engine.shutdown`, `engine.igniter_delay`, `engine.throttle`, `engine.chamber_pc`, `engine.vibration` |
| engine | 5 walls | `engine.throat_wall_temp`, `engine.coolant_temp`, `engine.nozzle_wall_temp` |
| stand | 1 water | `stand.deluge`, `stand.deluge_flow` |
| stand | 2 thrust | `stand.thrust`, `stand.power`, `stand.nitrogen_pressure` |
| stand | 3 outside | `stand.outside_pressure`, `stand.outside_temp` |

- **A channel that isn't named by its file** follows in a row of its own at the end of its bank, in the order of the file. So a family without the table still has a whole Console.
- **The title of a bank** names the part and its unit: "Oxygen tank 1", "Engine number 7".
- **Several parts of one family and one role,** such as eight engines, share one bank. That comes with the first vehicle that has them.

## 5.5 The faces

| Face | For | Cells | What it is |
|---|---|---|---|
| Guarded switch | `command.guarded` | 4 × 2 | The guard at the left, the switch at the right: two targets, two acts |
| Switch | `command.switch` | 4 × 2 | Its name, and one target for each state |
| Setting | `command.setting` | 6 × 2 | A tape over the whole range, with the mark of the hand. It can be dragged, moved by one step, or typed |
| Gauge | A reading that is always on the Console, except a level | 6 × 4 | Scale, needle, planned mark, band, limits, figure |
| Level | A level that is always on the Console | 3 × 4 | An upright tape with the same marks |
| Figure | Any other reading | 5 × 2 | Name, figure, and a short tape with planned mark and band |
| Annunciator | 4.6 | 5 × 1 | The name of the reading |
| Strip of time | 5.2 | the width of the banks × 3 to 6 | The Line, 60 s long at first: 15 s back and 45 s ahead (first figures) |
| Line | Any of these in a folded bank | 11 × 1 | Name, state or figure with its planned one, and the targets of a control |

- **Every reading has its Line,** the planned value with its band, on every face (interface direction, IFC-02). A strip shows it in time, the others for this moment.
- **A control shows three things:** where it stands, "by hand" if it was taken, and the thin mark of where the run wants it (4.3).
- **A control that can't act** keeps its face, in dim ink and crossed with one stroke, and says why (4.2).
- **A reading without a valid value** shows "no reading", or "no power". The face stays.
- **While the run waits at a step,** the bracket of the steps panel also stands around every control that this step has moved, for 2 s after each order (first figure). So the player sees what the Procedure just did.

## 5.6 How it is put together

A program does this, in this order. The numbers of the steps are used by the checks.

**In a bank that is open:**

1. **It shows** every control, every reading that is always there, every answer (5.3) and every reading with a caution or warning (4.6), as far as a sensor is fitted. All other readings are put away and can be brought back (5.8).
2. **The title** takes the first row of cells. Under it follow the rows of 5.4. A row with nothing to show is left out.
3. **A row is as high as its highest face.** Its faces stand from left to right in order. In a row that is 4 high, two faces of height 2 that follow each other share a column, one above the other, as wide as the wider one.
4. **The bank is as wide as its widest row.**

**The banks:**

5. **Banks of one family share a column,** one above the other. The columns stand from left to right in the order in which the text first moves a control of theirs, `on abort` left out. What it never moves comes last. For the supplied firing: both tanks, engine, stand.
6. **If the columns are together wider than the space** left of the right column, the last one goes under the lowest other one. That is repeated until they fit or one is left.
7. **If they still don't fit, or leave less than 3 rows for a strip,** one column is folded, and steps 5 and 6 start again. The columns without a guarded control are folded first, from left to right, then the others.
8. **A folded bank** has its title and one line for each guarded control and each channel that is always on the Console. It is 11 cells wide.
9. **If all are folded and it still doesn't fit,** the lines of all banks become one list in columns of 11 cells, as many as the space holds and as even as possible. The strips go if there is no room for them.
10. **If that is too long too,** the space scrolls. No article that goes on the first stand needs this.

**The strips** take the rows that are left: as many of the list as fit with 3 rows each, all equally high and at most 6.

The supplied article, by the script:

| Window, text | Cells | Folded | Strips | Rows of the steps panel |
|---|---|---|---|---|
| 1920 × 1080, 0.75 | 91 × 51 | none | 5 of 5 rows | 34 |
| 1920 × 1080, 1 | 68 × 38 | none | 4 of 3 rows | 21 |
| 1920 × 1080, 1.5 | 45 × 25 | all | 1 of 5 rows | 7 |
| 1920 × 1080, 2 | 34 × 19 | all, one list | none | 2 |
| 1280 × 720, 1 | 60 × 34 | none | 3 of 3 rows | 17 |
| 1280 × 720, 2 | 34 × 19 | all, one list | none | 2 |

At twice the text on the smallest window everything that must be there is in view at once: 6 controls and readings of each tank, 5 of the engine, 2 of the stand, 20 annunciators, the whole gate panel, and the running step with "Stop the test".

**Going one bank closer** (interface direction, "Step in") shows this bank alone in the space of all banks and strips, open, with every reading of the part. Rows that are too wide break. Annunciators, gate and steps stay where they are, and one action leads back.

## 5.7 When it changes

- **It is laid out** when an article comes onto the Console, when the window or the text size changes, and when the player changes something (5.8).
- **Nothing on it moves by itself while a test runs.** A sensor that is lost keeps its face. A caution lights an annunciator and brings nothing forward. An open gate fills a panel that was there before.
- **The same article, text, window and changes give the same Console,** to the cell. The layout is a list of names and rectangles, so a program can read it without a screen.

## 5.8 What the player may change

| The player may | From |
|---|---|
| Fold and open a bank. It then goes last, or first, in step 7 | the Stand |
| Choose the wording of an instrument: Plain, Working, Raw | the Stand |
| Put a reading away and bring one back | the Stand |
| Move an instrument to another place, row or bank | the Stand |
| Choose the strips and their order. Chamber pressure can't be taken off the list | the Stand |
| Make a bank of their own, name it, and place it among the columns | the Seat |
| Give an instrument another size: line, its own, or large, which is one and a half times each way | the Seat |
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
wording = "plain"

[[instrument]]
channel = "engine.pump_temp"
away    = false
```

- **It is applied to the tables of 5.3 and 5.4,** and then steps 1 to 10 run. So a change made on a large screen holds on a small one.
- **It belongs to the draft of the assembly** and goes along into its blocks. It is no part of what makes a block: changing it makes no new block and touches no Heritage.
- **A change whose channel isn't there** is kept and does nothing. One line says so when the Console is laid out: "One change has no instrument on this article: vibration." When the sensor is back, so is the change.
- **A channel the changes don't name** stands where the rules put it.

## 5.9 Instruments that are on no Console

A gauge that hangs on a tank has no wire (BEN 1.8). So the Console can't show it, and it isn't left out silently either:

- **In the title row of its bank** stands "Gauge on the tank" with one control, "Look". On the first stand there are four: one on each tank, one on the nitrogen bottles, and the thermometer on the wall.
- **"Look" moves the view** out to the stand and up to the gauge, and one action leads back. The Console goes on meanwhile. What the hand has taken stays taken (4.3), and an alert says if something needs the player.
- **There it can be held up** like any instrument: flat on the screen, at the text size of the player, in three wordings. The figure is what an eye reads: a whole division, and a scale has 50 of them. Its error is that of BEN 1.8, 1.5% of the full scale.
- **It has no Line, no strip and no annunciator,** and no Procedure can read it. When the Record cites it, it counts as seen (REC 4.4).
- **It works without power,** in every state of a test, and while the game is paused.

That is its use. When a sensor and its gauge disagree, or the power is gone, the player goes and looks.
