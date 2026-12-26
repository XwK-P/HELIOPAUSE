# 02 The Bench

The Bench is the place where the player designs (GDD 2.5). It draws, and does not photograph ([interface direction 4.2](../../direction/30-interface.md)). This document says what is on it and how it behaves. The rules for the values themselves are in [01](01-articles.md).

## 2.1 What is on it

| Part | What it shows | Always in view |
|---|---|---|
| **The drawing** | A section and an elevation of the Article, to scale, with its dimensions. The dimensions that can be dragged are the ones in 3.11 and 4.10. The part under edit is drawn in the heavier line | yes |
| **The values** | Every value of 3.2, 3.3 and 4.2, 4.3, in the family's order, under the names of the subsystems. One tenth of them carry most designs, so those stand first: propellants, thrust, chamber pressure, area ratio, metal | in reach |
| **The Margin Sheet** | 1.6 | yes |
| **The Lines** | The predicted traces of the plan, each with its band: at first chamber pressure, thrust, throat wall, and both levels. Any channel of the Console can be added | yes |
| **The bill** | Work and days: to build this unit, to the next firing, and for a firing and its turnaround, with the date on the calendar | yes |
| **What a test would teach** | 2.6 | in reach |
| **The Commit to build** | 2.7 | in reach |

At the smallest window and at twice the text size, what is always in view must still be so. The drawing may then shrink to its section alone.

**When an assembly is open,** the drawing shows all its parts. Picking one opens it, and the sheet keeps showing the whole, with the lines of that part first.

**The first time.** The Bench opens straight after the first firing (GDD 3.3), with the article that just fired, its plan, and the band that the firing narrowed marked as narrowed. Nothing has to be filled in, and nothing blocks the way back to the stand.

## 2.2 What a change does, and how fast

Every edit is one step of the same chain.

| After the edit | Within | What appears | How it is drawn |
|---|---|---|---|
| The value | one frame | The new number or dimension under the hand | in the color of the hand |
| Values solved and sized, figures, sheet, bill | 50 ms | `settle` and `design` on the new values (5 ms of it, [technical design 06, 7.3](../../tech/06-content-and-assets.md#73-the-design-calculation)) | band with a dashed edge while the figures come from `design` and not from runs |
| The Lines and their bands | 50 ms | The old runs shifted by the edit, with the sensitivities of PRE-M7. The band widens for a design that moved away from what was tested | band with a dashed edge |
| New runs of the plan | 1 s | 48 runs of the whole firing in the background (PRE-M4). Every edit stops them and starts them again | band with its solid edge |
| The last digit of the bands' width | 10 s | The factor f₉₉ of PRE-M6 for the traces shown. Until then the last known factor is used | no change of style |

- **Only the edge of the band changes.** The predicted trace is a dashed line at all times and everywhere (interface direction 2.1). "Dashed band" in PRE-M7 means its edge.
- **The bound of 50 ms is from input to picture,** on a Minimum computer, while a mission runs at 1x.
- **During a drag** the first three rows follow the hand. New runs wait until the hand has rested for 100 ms.
- **When a run takes another turn,** such as an engine that stops early in some of the 48, the Bench follows PRE-M4 and draws the branches by name. It gives no count and no share.
- **A Commit never uses a band with a dashed edge.** If one is still open, the Commit panel says "bands are being computed" until it isn't, which takes a second.
- **If a figure has no band,** because nothing like it was ever tested, it has the widest one of PRE-M1, not none.

## 2.3 The drawing answers

- Dragging a dimension changes the value beside it, and typing changes the drawing. Neither lags behind the other.
- A dimension the player can't drag says which values it follows when it is picked.
- The hot wall, the skin and the coolant passage are too thin to see at scale. A round detail beside the section shows the throat at ten times the scale, with wall, passage and outer wall in true proportion.
- A part under its limit is drawn plainly. A part past a limit gets a leader line with the name of the line and "past its limit", from the place where the trouble is: the throat, the inlet, the nozzle edge.
- The parent block can be laid under the draft as a thin outline.

## 2.4 Asking for a result

An engineer starts from a thrust, not from a throat. The player types the result, the Bench solves for the value (3.6, 4.6, 5.2) and says so: "120 kN needs a throat of 271.5 mm."

A result can be **held**. It then carries a small lock in the color of the hand, and the value beside it moves with every later edit. Holding a result and typing its value contradict each other, so typing the value releases the result, and the Bench says it did. If held results can't be met, that is one of the reasons of 3.7, and the drawing stays at the last design that closed.

## 2.5 Three answers

| Answer | When | What the Bench does | Can it be built? |
|---|---|---|---|
| **It closes** | Every line is within its limit, or close to it | Shows it | Yes |
| **It is past a limit** | The center of at least one line is past its limit | Shows it all the same: the figures, the Lines with the moment at which the limit is crossed, and one sentence for the worst line: "The throat wall passes its limit 0.9 s after ignition." | **Yes,** and fired. The Commit names the lines that are past |
| **No engine closes** | One of the reasons of 3.7, 4.6 or 5.1 | Keeps the last design that closed on the drawing and the sheet, in dim ink, shows the reason in one sentence, and offers the nearest value that closes | No, there is nothing to build |

The difference between the last two matters. "Past a limit" is the agency's expectation, and the player may think it wrong or want to see it happen. "No engine closes" is arithmetic, and nobody can weld it.

**The Bench never repairs a design by itself.** It doesn't turn another value to make a line fit. It says which values move a line, the strongest first, with the direction: "To cool the throat wall: thinner wall, more film, less pressure, copper." That is the answer to a question the player asks by picking the line. It isn't shown unasked.

## 2.6 What a test would teach

The Bench is where the player decides whether a firing is worth five days. Simulation document 15 computes what a test would tell the agency before it is made (PRE-M3). The Bench lists tests, each with what it narrows and what it costs:

| Test | Band of thrust | Band of specific impulse | Days | Word |
|---|---|---|---|---|
| First firing of engine number 7, 30 s | ±2.0% to ±0.7% | ±1.6% to ±1.0% | 5.1 | |
| Firing number 7 again, the same plan | ±0.73% to ±0.68% | ±0.97% to ±0.93% | 5.1 | |
| Its fifth firing, the same plan | ±0.65% to ±0.64% | ±0.90% to ±0.90% | 5.1 | teaches nothing new, and `wear` is past its limit |
| First firing of number 8 | ±2.0% to ±0.7% | ±1.6% to ±1.0% | 6.1 | |
| First firing of the draft at 20 bar | ±3.1% to ±0.7% | ±2.0% to ±1.0% | 32 | |

- **The list has at most eight rows:** the plan as it stands, the same with one more unit, the same at the lowest and highest throttle that no firing has reached, the same for longer, and the draft that is open. The player can add a plan of their own to it.
- **The order is by days,** the shortest first. The Bench doesn't rank by worth and recommends none.
- **"Teaches nothing new"** stands beside a test that would narrow no band on the sheet by more than 1% of its width. It is the measure by which delegated flights may be advanced from a table (GDD 7.3, item 2).
- **Reaching new conditions counts.** A firing at 60% thrust may narrow no band of the plan at full thrust. It widens what the Envelope covers, and the row says "reaches 60% to 100% thrust".
- **A test can also find a flaw,** and no list can say that beforehand. One sentence under the list says so once: "A firing can also find what nobody expects."
- **The numbers come true.** The band after a real firing is the one the list gave, to within a tenth of its width, whatever the firing measured, unless a reading lies so far off that the agency doesn't absorb it (PRE-M3).

## 2.7 The Commit to build

Building is a Commit: it spends weeks that don't come back, and it turns a draft into a block. The panel is the one of the interface direction, section 5, and shows:

- what is built: the block's name and number, and which subsystems keep their Heritage
- how many units, 1 by default
- the quality level (1.7), C by default, with hours and days for each
- the hours for the unit and, for a new block, the hours for drawings and tools (1.9)
- the date it will be ready, with what the assembly building has to do before it
- the prediction: the closest limit and every line that is past its limit, by name

Nothing asks "are you sure". A design with a line past its limit takes the same two actions as any other, and the sentence naming the line stands where the hand goes.

What is ordered can be canceled until it is ready. The hours spent are gone. The block stays a block, because its drawings exist.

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

Free Flight has no workforce and no calendar. The bill then shows hours and days in dim ink with the words "not charged here", a build takes no time, and everything else is the same. What a firing teaches there stays there (GDD 11.2).

Outside any campaign, the Bench opens a family file from a folder and reads it again when it changes, for people who write families ([technical design 06, 7.4](../../tech/06-content-and-assets.md)).

## 2.11 Without a screen

Everything on the Bench can be done and read by the headless program, with the same functions: open a block, set, solve, hold, read the sheet, the bill and the tests, compare, and Commit to a build. What a test agent reads is what the player sees, state and words included. That is how most of the checks in [06](06-checks-and-open-points.md) run.
