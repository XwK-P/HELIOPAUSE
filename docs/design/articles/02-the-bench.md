# 02 The Bench

The Bench is the place where the player designs (GDD 2.5). It draws, and does not photograph ([interface direction 4.2](../../direction/30-interface.md)). This document says what is on it and how it behaves. The rules for the values themselves are in [01](01-articles.md).

## 2.1 What is on it

| Part | What it shows | Always in view |
|---|---|---|
| **The drawing** | A section and an elevation of the Article, to scale, with its dimensions. The dimensions that can be dragged are the ones in 3.11 and 4.10. The part under edit is drawn in the heavier line | yes |
| **The values** | Every value of 3.2, 3.3 and 4.2, 4.3, in the order below. Under each part stand its sensors, with their counts (3.9, 4.8) | in reach |
| **The plan** | The eight values of 5.4 | `duration` and `throttle` |
| **The unit** | Whose bands and wear the sheet shows, and which unit would go onto the stand | yes |
| **The Margin Sheet** | 1.6 | its head, and the first three lines that are past or close. The rest are counted: "and 5 more past their limits" |
| **The Lines** | The predicted traces of the plan, each with its band: at first chamber pressure, thrust, throat wall, and both levels. Any channel of the Console can be added | yes |
| **The bill** | Work and days: to build this unit, to the next firing, and for a firing and its turnaround, with the date on the calendar | its totals |
| **What is booked** | Each unit, firing and flight that is booked for this design, with its name, its line and its controls (SIT 1.6). Only in a campaign, and only until the Manifest appears with the first hand-over (SIT 1.1) | the name and line of the one that comes next |
| **What a test would teach** | 2.6 | in reach |
| **The Commit to build** | 2.7 | in reach |
| **To the stand, to the Simulator** | Two controls that take article, unit and plan along. The Commit that starts the count, and mounts what isn't on the stand yet, is on the Console (5.4) | yes |

**The order of the values.** A few of them carry most designs, so these stand first:

- for an engine `propellants`, `throat_diameter`, `chamber_pressure`, `area_ratio`, `mixture_ratio` and `wall_material`. The thrust stands beside the throat's diameter, as the result that the player usually holds (2.4)
- for a tank `contents`, `diameter`, `barrel_length`, `relief_pressure` and `material`
- for every other kind the first five of its table in documents 08 and 09

All others follow under the names of the subsystems, each once, under the first subsystem that it touches and in the order of the schema. A value that touches every subsystem stands under "The whole engine" or "The whole tank".

**At the smallest window,** 1280 by 720 points (first figure), and at twice the text size, what the last column names must still be in view. The drawing may then shrink to its section alone, and the rest scrolls.

**When an assembly is open,** the drawing shows all its parts. Picking one opens it, and the sheet keeps showing the whole, with the lines of that part first.

**The first time.** The Bench opens straight after the first firing (GDD 3.3), with the article that just fired and its plan. Once the result is kept, a band that the firing narrowed has its old range beside it until the first edit: "was 806 to 866 K". Nothing has to be filled in, and nothing blocks the way back to the stand.

**While a result waits to be kept** ([REC 1.2](../record/01-the-record.md#12-when-a-test-ends-and-when-its-result-is-kept)), the bands are still the old ones. One line at the head of the sheet says so: "3 bands will narrow when firing 7 is kept", with the control "Keep it" beside it. A band counts if it would narrow by more than 1% of its width, for this unit or the next (2.6).

**Whose bands these are.** After a firing the sheet shows the unit that fired. The player can pick any other unit on hand, or the next one of the block. When a value of the design changes, it becomes the first unit of a new block. Its bands are wider for two reasons, and only one of them is the change, so one sentence says it: "Wider, because this will be another engine. Number 7 keeps its bands." Without it, the thrust band of a draft at 17 bar would go from ±0.7% to ±2.2% and seem to say that any change makes the agency forget.

## 2.2 What a change does, and how fast

Every edit is one step of the same chain.

| After the edit | Within | What appears | How it is drawn |
|---|---|---|---|
| The value | one frame | The new number or dimension under the hand | in the color of the hand |
| Values solved and sized, figures, sheet, bill | 80 ms on a Minimum computer, 50 ms on a Recommended one | `settle` and `design` on the new values (5 ms of it, [technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation)) | band with a dotted edge and the word APPROXIMATE while the figures come from `design` and not from runs |
| The Lines and their bands | the same | The old runs shifted by the edit, with the sensitivities of PRE-M7. A level is shifted in kilograms and then divided by the capacity of the draft. The band widens for a design that moved away from what was tested | the same |
| New runs of the plan | 1 s | 48 runs of the whole firing in the background, and one with every uncertain quantity at its mean (PRE-M4). Every edit stops them and starts them again | band with its solid edge |
| The last digit of the bands' width | 10 s | The factor f₉₉ of PRE-M6 for the traces shown. Until then the last known factor is used | no change of style |

- **Only the edge of the band changes.** The predicted trace is a thin dashed line at all times and everywhere (interface direction 2.1). So an unfinished band can't have dashes. It takes the dotted line and the tag that the interface direction gives to an answer that isn't worked out (7.4). "Draw the band dashed" in PRE-M7 means this.
- **PRE-M7 asks for new runs only after a move of 5%.** The Bench starts them at every edit, because a Commit needs finished runs of the final draft.
- **The printed figure is the one run at the mean.** The band stands around the average of the others, so the two can differ by a hair.
- **The bound is from input to picture,** while a firing runs at 1x in the background. It is the budget of [technical design 08](../../tech/08-platforms-and-performance.md), section 5.
- **During a drag** the first three rows follow the hand. New runs wait until the hand has rested for 100 ms.
- **When some runs take another turn,** such as an engine whose tank is dry early in some of the 48, PRE-M4 asks for 128 runs, and the bound is 3 s. The Bench draws each branch and names it by its first event that the main group lacks: "if the oxygen runs out first". It gives no count and no share.
- **A Commit never uses a band with a dotted edge.** If one is still open, the Commit panel says "bands are being computed" until it isn't, which takes a second.
- **Where no runs can come,** the band of `design` is the last word. It has a solid edge, and no Commit waits. That holds for a part without a plan, for an article that doesn't go on this stand, and for every line judged "set" (5.5).

**When a design is past a limit,** the Lines must still say something, because this is the screen of every attempt to find where it breaks. On the Bench the runs fly with parts that can't break (PRE-M4). The traces go on past the moment at which the first limit is crossed, in dim ink, and at that moment stands the name of the line. So the player reads two things: when it gets there, and what would follow if it held. A turbine that races is drawn only up to the speed at which its shaft would burst (PRP-M7).

**When a figure has no band.** A line for which nobody has described the uncertainty shows its value with "no prediction band yet" (PRE-M2). In this half that is `boil-off` alone (5.5). A line or figure that is only counted, such as the hours, has no band and says nothing about it.

**When hardware surprises are off** (GDD 8.1), units don't differ from their design. The bands then hold only the weather, the loading and the wear, and the Bench says "hardware surprises are off" once, at the head of the sheet.

## 2.3 The drawing answers

- Dragging a dimension changes the value beside it, and typing changes the drawing. Neither lags behind the other. When a drag reaches a design that doesn't close, the number under the hand goes on, and the drawing stays, in dim ink, at the last design that closed.
- A dimension the player can't drag says which values it follows when it is picked.
- The hot wall, the skin and the coolant passage are too thin to see at scale. A round detail beside the section shows the throat, large enough that wall, passage and outer wall together fill half its width, in true proportion and with its scale written on it. For a tank it shows where barrel, dome and foam meet.
- A part under its limit is drawn plainly. A part past a limit gets a leader line with the name of the line and "past its limit", from the place where the trouble is: the throat, the inlet, the nozzle edge.
- The parent block can be laid under the draft as a thin outline.

## 2.4 Asking for a result

An engineer starts from a thrust, not from a throat. The player types the result, the Bench solves for the value (3.6, 4.6, 5.2) and says so: "120 kN needs a throat of 271.5 mm."

A result can be **held**. It then carries a small lock in the color of the hand, and the value beside it moves with every later edit. With 120 kN held, going from 16 to 20 bar shrinks the throat from 271.5 to 238 mm. Holding a result and typing its value contradict each other, so typing the value releases the result, and the Bench says it did. If held results can't be met, that is one of the reasons of 3.7, and the drawing stays at the last design that closed.

## 2.5 Four answers

| Answer | When | What the Bench does | Can it be built? |
|---|---|---|---|
| **It closes** | Every line is within its limit, or close to it | Shows it | Yes |
| **It is past a limit** | The center of at least one line is past its limit | Shows it all the same: the figures, the Lines as in 2.2, and one sentence for the worst line: "The alcohol runs out 39 s after the start." | **Yes,** and fired. The Commit names the lines that are past |
| **It doesn't go on this stand** | One of the three reasons of 5.1 | Shows everything about each part, says the reason in one sentence, and shows no Lines and no bill for a firing, because there can't be one | Yes, if a bay takes it (7.7). It can't be mounted here |
| **No engine closes** | One of the reasons of 3.7 or 4.6 | Keeps the last design that closed on the drawing and the sheet, in dim ink, shows every reason that holds, one sentence each, and offers the nearest value that closes | No, there is nothing to build |

The differences matter. "Past a limit" is the agency's expectation, and the player may think it wrong or want to see it happen. "No engine closes" is arithmetic, and nobody can weld it. An engine too large for this stand is a good engine that waits for a larger one.

**The worst line** is the one past its limit whose crossing comes first in the plan. Among lines that are crossed at the same moment, it is the one with the least room left. The moment depends on where 5.5 judges the line:

| Judged | The line is crossed |
|---|---|
| Set | before the start |
| Whole run | at the first moment past the limit |
| Steady | at the moment from which the trace stays past the limit into the steady stretch, so it can lie before 3 s. Passing through on the way up doesn't count |
| End | when what it counts is used up |

**The Bench never repairs a design by itself.** It doesn't turn another value to make a line fit. It says which values move a line, the strongest first, with the direction: "To cool the throat wall: copper, but then the burnout line may pass its limit; a thinner wall; less pressure; more film." That is the answer to a question the player asks by picking the line. It isn't shown unasked. "The strongest" is the value that moves the line furthest from its limit when it changes by a tenth of itself, for a share by 0.05, or to another name. Changes of less than one percentage point of "used" are left out. A value that would bring another line close to its limit or past it is named with that line.

## 2.6 What a test would teach

The Bench is where the player decides whether a firing is worth five days. Simulation document 15 computes what a test would tell the agency before it is made (PRE-M3). A firing teaches two things: much about the unit that fired, and a little about every other unit of the design. The Bench lists tests, each with both and with what it costs. The bands below are those of thrust and of specific impulse, on the first day:

| Test | This unit | The next unit of its block | Days | Word |
|---|---|---|---|---|
| First firing of engine number 7, 30 s | ±2.04% to ±0.72%; ±1.62% to ±0.99% | ±2.02%; ±1.61% | 5.1 | |
| Firing number 7 again, the same plan | ±0.72% to ±0.68%; ±0.99% to ±0.93% | the same as before | 5.1 | |
| Its fifth firing, the same plan | ±0.65% to ±0.64%; ±0.90% to ±0.89% | the same as before | 5.1 | teaches nothing new, and `wear` is past its limit |
| First firing of number 8 | ±2.02% to ±0.72%; ±1.61% to ±0.99% | the same as before | 6.1 | |
| Build and fire the draft at 20 bar | ±3.14% to ±0.72%; ±1.97% to ±0.99% | ±3.14% to ±2.41%; ±1.97% to ±1.78% | 34.0 | |

This is what the table is for. Four firings of the same design say more and more about one engine, and almost nothing about the next. The firing of a new design is the only one that narrows what the agency knows about designs.

- **Any line can be asked, not only thrust.** The first firing of number 7 also narrows its throat wall from ±30 K to ±19 K. A row opens to all its lines.
- **Taking an engine apart is a test too.** Once the job `teardown` exists ([10.3](10-wear-teardown-life-support.md#103-taking-a-unit-apart)), each unit that has fired is one more row. Its columns are the bands of `wear`.
- **The list has at most eight rows:** the plan as it stands, the same with the next unit on hand, the same at the lowest and at the highest throttle where every line is within its limit, the same for as long as the tanks last, and the draft that is open. The player can add a plan of their own to it.
- **Days** count until the stand is free again, with building if the unit doesn't exist yet, and at the full price of every job, whatever is already done on the day. **The order is by days,** the shortest first. The Bench doesn't rank by worth and recommends none.
- **"Teaches nothing new"** stands beside a test that would narrow no band on the sheet by more than 1% of its width, neither for this unit nor for the next. It is the measure by which delegated flights may be advanced from a table (GDD 7.3, item 2).
- **Reaching new conditions counts.** Five conditions of a firing are compared with those that this block has reached: the lowest thrust, the highest thrust, the mixture ratio, the length of the run and the lowest inlet pressure (PRE-M9). A condition is new when its point lies outside the range of PRE-M9, which is a novelty above 0.25, and milder ones count as covered. For one condition alone that takes about half its length scale, so a thrust 7% lower or a run longer by an eighth of the design life. A firing at 60% thrust may narrow no band of the plan at full thrust. It widens what the agency has shown, and the row says "reaches 60% thrust". Such a row never says "teaches nothing new".
- **A test can also find a flaw,** and no list can say that beforehand. One sentence under the list says so once: "A firing can also find what nobody expects."
- **The numbers come true.** The band after a real firing is the one the list gave, to within a tenth of its width, whatever the firing measured. There are two exceptions: a reading that lies so far off that the agency doesn't absorb it, and a finding of the inspection, which can move and widen `wear` ([PRE-M3](../../simulation/15-prediction-and-explanation.md)).

## 2.7 The Commit to build

Building is a Commit: it spends weeks that don't come back, and it turns a draft into a block. The panel is the one of the interface direction, section 5, and shows:

- what is built: the block's name and number, and which subsystems keep their Heritage
- how many units, 1 by default
- the quality level (1.7), C by default, with hours and days for each
- the hours for the unit and, for a new block, the hours for drawings and tools (1.9)
- the date it will be ready, with what the assembly building has to do before it
- the prediction: the closest limit and every line that is past its limit, by name

Nothing asks "are you sure". A design with a line past its limit takes the same two actions as any other, and the sentence naming the line stands where the hand goes.

Whether an order can be canceled, and what comes back, belongs to the document on Sites (1.9). Whatever it decides, the block stays a block, because its drawings exist.

## 2.8 Comparing

- A draft is always compared with the block it came from (1.6). The player can pick any other block of the family or another draft in its place.
- Up to three designs can stand side by side, sheets only. Lines are in the same place in each.
- The Bench doesn't total, score or rank designs.

## 2.9 What the Bench doesn't do

- It shows no chance of failure and no reliability figure (GDD 5.6), and doesn't mark a design as good.
- It shows no locked or grayed family, choice or value. What the agency hasn't studied isn't on the Bench, and the Manifest is where Studies are (GDD 6.7).
- It doesn't tell a hidden truth. Two units of one block look the same here until a firing tells them apart.
- It asks for no form (GDD 5.3). Name, notes and quality level have defaults.
- It doesn't touch the clock.

## 2.10 In Free Flight and without a campaign

Free Flight has no workforce, and work takes no time there (CAM 2.12). The bill then shows hours and days in dim ink with the words "not charged here". Hardware surprises are off there unless the player turns them on (GDD 8.1, 11.2), so 2.2 applies, the list of 2.6 says only what new conditions a test would reach, and the quality level is hidden. What a firing teaches there stays there.

Outside any campaign, the Bench opens a family file from a folder and reads it again when it changes, for people who write families ([technical design 06, 7.4](../../tech/06-content-and-assets.md)).

## 2.11 Without a screen, and who answers what

Everything on the Bench can be done and read by the headless program, with the same functions: open a block, set, solve, hold, read the sheet, the bill and the tests, compare, and Commit to a build. What a test agent reads is what the player sees, state and words included. That is how most of the checks in [06](06-checks-and-open-points.md) run.

The answers come from a few functions, and the core charges with the same ones. So what is shown is what is charged.

| Question | Function | Rules in |
|---|---|---|
| What do these values give? | `settle`, `design` | 3.4 to 3.9, 4.4 to 4.8, 5.5 |
| Which value is the nearest that closes? | One of its own in `helio-design`, called when a design doesn't close and the hand has rested for 100 ms | 3.7 |
| Which values move this line? | One of its own, called when the player picks a line | 2.5 |
| Which subsystems differ between two blocks? | One of its own | 1.4, 1.5 |
| What do drawings and tools cost, given the blocks that exist? | One of its own | 1.9 |
| How many days are these hours on this Site? | One of its own | 1.9, 5.7 |
| How wide is the band, and what would this test teach? | The prediction | 2.2, 2.6, and simulation document 15 |
