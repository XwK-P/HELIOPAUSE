# 4. The Why trace

The Why trace answers one question, asked again and again: what caused that? It starts at what went wrong and walks back, one event at a time, as far as an instrument, a person or a wreck can carry it. Then it says that it doesn't know. It never guesses (GDD 5.10).

The walk itself is PRE-M11 of [document 15](../../simulation/15-prediction-and-explanation.md). This document says what the player sees, in which words, and exactly which reading shows which event at the Stand.

## 4.1 What stands there before anyone looks

**The free part.** Once a test has gone wrong and something has detected it, the game shows three things, on the Console and on the test's page:

> **Engine number 7, pumps. 59.1 s after the start.**
> The engine is gone. Every channel was recorded.

- **The unit and the part,** by the subsystem's name in the family file (BEN 3.1, 4.1). Not the mechanism: that is the first answer of the trace.
- **The moment,** counted from the start command at the Stand, from liftoff in a flight, and as a date in a long mission. If nothing was started, it is the time of day. It is the first observation of the failure.
- **What was lost and what was recorded,** in one or two sentences (GDD 9.2). The words are in 5.7.

**Before the player has accepted the result, that is all there is,** with the traces of every reading and their Lines, which the player has just watched. The chain opens when the result is kept (1.2). A rewind has to be a choice between a lost engine and what it can teach, and a player who had already read the answer would only pay for it by being honest (GDD 5.9, 5.15).

On a flight that goes on for days after a failure, the player may keep the loss and open the trace while the flight goes on. The way back to the gates passed so far then closes. The Last Good Moment and the statements about causes (4.7, 4.8) wait until the flight has ended.

**If nothing has detected the failure, nothing is shown.** If a vehicle has fallen silent, the free part reads "Contact lost" with the time of the last report (PRE-M11).

## 4.2 Where a trace starts

Four definitions, so that every program finds the same event:

1. **The outcomes** of a test are its observed events of severity 3 or more. If there are none, they are those of the highest severity that was observed, and none if that is 0. From these, every event goes that is an ancestor of another one of them, so a burst goes when the explosion it caused stays. Two failures that have nothing to do with each other are two outcomes. They are ordered by severity, then by id, and four are kept. This is done when the test ends. A loss that only the inspection finds is added on the page at that moment, if it isn't an ancestor of one that stands there. The row of the test stays as it was written (1.3). A stage that a text of the flight drops on purpose, and that no text flies any further, isn't lost. What happens to it afterward is no outcome, unless it harms something else.
2. **The outcome,** where this folder speaks of one, is the first of them.
3. **The free part** of an outcome is the first loss that led to it: walk back over observed events, and take the earliest one of severity 3 or more. If there is none, it is the outcome itself. Its part and its first observation are what 4.1 shows. This is done when the test ends, and stays as it was then. What the inspection finds goes into the trace and changes no free part. A loss that it adds has its own free part from then on.
4. **A trace** starts at an outcome. The player can also start one at any observed event of severity 1 or more, and at any reading that left its band: its mark on the strip has the control "Why?".

An engine whose chamber bursts and then explodes has the explosion as outcome and "chamber, 0.4 s after the start" as free part. An engine that chugs and lives has the chugging as outcome, no loss and no Inquiry, and its trace can be asked for just the same. An engine that a rule stopped has the stop as outcome, and its trace leads back to what the rule saw.

## 4.3 Walking back

The trace is a chain drawn from the outcome back toward its cause (interface direction, 4.5). At first it shows the outcome alone, with the control **"Why?"**. Each use opens the next event and gives that one its own "Why?". Beside the chain stands **"Show the whole chain"**, and a setting makes that the usual way. Nothing is spent by either.

We open it one step at a time because each answer is the next question. A chain of five links read at once is a diagram. Read one by one, it is an explanation, and the place where it stops is an answer too.

**Each link shows:**

| Part | Example |
|---|---|
| The time | 59.1 s |
| One sentence (4.6) | The pumps raced to 12,310 rpm. They are built for 11,930 rpm. |
| Who saw it | Pump speed |
| The strip of that reading, from 5 s before to 1 s after, with its Line, its band and a mark at the moment | |
| The words that join it to the event below | *because they had lost their load:* |

- **The joining words** come from the kind of the link: "because" for `caused`, "made possible by" for `enabled`, "with a part from" for `contributed`, "ordered by" for `commanded`, "a report of" for `observed`. One pair has its own, since the step isn't plain to everybody: from racing pumps to a dry tank, an empty line or lost suction it is "because they had lost their load:".
- **Several observers:** the first by id is named, the others are listed when the player asks who saw it.
- **A person, a record or a wreck** stands where the instrument stands otherwise: "Seen from the stand", "Build record", "Found at the inspection, 8 January".
- **An order that a rule gave** is followed by the reading the rule acted on, and that by what made it read so (3.5).
- **A fork** has one branch for each parent with a share of 10% or more. The largest comes first, at most five are drawn, and the rest is one line: "and 3 smaller ones". Equal shares stand in the order of time. Shares are printed only where the cause is a sum (wear, dose, fatigue, a burn's shortfall), as "57% of what went beyond the plan". On other links the wording of 4.8 says how much each mattered.
- **An event with two children** is drawn once.
- **An earlier test is where a trace ends.** Use from earlier firings is an origin, with a link to their pages. Each of them has its own trace if something passed a limit there. In the same way the trace of a count that was ended by an inspection stops at what that found, with a link to the page of the firing it belongs to.
- **The three wordings** (interface direction, 3.1): Plain is the sentence. Working adds the strip with the live value, the plan and the gap. Raw adds the row of the log as it is stored, but only fields that may be printed (3.2).

## 4.4 Which reading shows which event

An event stands in the trace only if one of these saw it. For the Stand, this table is complete and replaces the general column of PRE-M10. The names are channels of BEN 3.9 and 4.8. "{tank}" is the tank in question, "{side}" is `oxygen` or `fuel`.

**What a reading is measured against** is the same here as at the annunciators of the Console ([Procedures, 4.5 and 4.6](../procedures/04-running-a-test.md)), so what lit during the test is what the trace names:

- **Asked for** is the throttle as it stands, times the rated value of the engine.
- **A sound engine's vibration** and **the pressure that a pump needs** at its speed are the two formulas of that table.
- **Planned,** for the gas in a tank, is the outside air's pressure while the run wants the vent open, also after an early stop or a no-go. While it wants the vent shut, it is the predicted trace.

The predicted trace alone would not do. It holds whatever the plan itself does wrong, and after an early stop it goes on as if nothing had happened, so every such stop would end with two tanks that had "lost" their pressure.

| Event | During the firing, any one of | It shows it when it reads | After `inspect` |
|---|---|---|---|
| `engine-started/lit` | `chamber_pc`; seen | over half of the pressure asked for | |
| `engine-started/did-not-light` | `chamber_pc`; seen | under a tenth of that, 1 s after the start command | |
| `engine-started/spiked` | `chamber_pc` | over the limit of `chamber-pressure` in the first second of flame | |
| `engine-stopped` | `chamber_pc`; seen | under a tenth of the pressure asked for | |
| `engine-limit/pump-speed` | `pump_speed` | over the limit | |
| `engine-limit/throat-wall` | `throat_wall_temp` | over the limit | |
| `engine-limit/turbine-temp` | `turbine_temp` | over the limit | |
| `engine-limit/chug` | `chamber_pc`, `oxygen_manifold`, `fuel_manifold` | a swing: the highest value of one second is more than a tenth above the lowest | |
| `engine-limit/oxygen-suction` | `oxygen_inlet` | under the pressure that this pump needs at this speed | |
| `engine-limit/fuel-suction` | `fuel_inlet` | the same | |
| `engine-limit/separation` | `vibration` | over 1.5 times that of a sound engine | |
| `engine-limit/wear` | `vibration` | over 2 times that of a sound engine | |
| `engine-limit/turbine-gas` | `peroxide_level` | 0.02 or less | |
| `engine-part-failed` | `chamber_pc`; seen | under half of the pressure asked for, from 1 s after the start command or an order to the throttle until the order to stop | yes |
| `instability` | `vibration` | over 5 times that of a sound engine | yes |
| `tank-pressure` | `{tank}.gas_pressure`, `{tank}.gas_gauge` | past the limit of 3.4 | |
| `valve-failed` | the position reading of that valve | more than 0.05 from where it was ordered, 1 s after the order | yes |
| `ran-out/dry` | `{tank}.level` | less than 0.01 above what can't be drawn | |
| `ran-out/line-empty` | `{side}_inlet`, `{side}_flow` | under the pressure that the pump needs; under a tenth of the flow asked for | |
| `leak-or-fire/leaks`, `leak-or-fire/burns`, `leak-or-fire/exploded` | seen | | yes |
| `load-over-strength/wall-strength` | `fuel_pump_outlet` | less `chamber_pc`, more than the wall is rated for | yes |
| `load-over-strength/skin` | `{tank}.shell_strain` | more than the strain at the rated load | yes |
| `load-over-strength/outside-pressure` | seen | | yes |
| `sensor-failed` | another reading of the same quantity | more than 5 times the spread of one sensor away from this one, for 1 s | yes |
| `command`, `gate`, `abort`, `phase`, `band-left` | known when made | | |
| `decision`, `ground-work` | on record | | |
| `decision/block-frozen`, `ground-work/built` | | | yes, with a finding |

- **What the observation holds** is the reading in its own quantity, at the first moment at which the third column is true. For `wall-strength` it is the difference of the two readings. The thresholds of the third column that aren't limits of the Margin Sheet are first figures.
- **A reading shows an event that is there, and never makes one.** Noise can delay it or hide it. A threshold passed with no event behind it is at most a reading outside its band.
- **"Seen"** is what the people and the camera at the stand see of every firing: a flame, its end, a burst, a tank that folds. It costs nothing, needs no sensor and gives no number.
- **After `inspect`** means that the job is done (BEN 5.7), 2.0 days after the firing. The trace then gains what the wreck shows, and says so once on the test's page: "The inspection added two events." Until then a gap that the wreck may close says "The inspection may show more, on 8 January".
- **The inspection can find four things,** also several at once: a broken part, a flaw, a strength or life that stands a tenth or more below the center of the belief, and more wear than was expected. It says "Nothing found" only if it was none of them. The third takes a part that was opened after a loss. When wear is more than expected is in PRE-M3.
- **A build or a frozen block as a cause** says something that no record knew: that this unit was weak, or that the design has a flaw. That takes a finding of the second or third kind: a flaw, or a low strength or life. Without one, the build is neither shown as a cause nor listed at a gap. More wear than expected isn't enough: it says how much was used and not why. The build itself, with its date and quality level, is on record from the first day and stands in the biography.
- **The name of a mechanism** (3.8) needs more than the sight of a burst engine. It is known when the part has been inspected, or when the crossing that caused it is itself shown. A design, an order or a build among its causes doesn't make it known. Until then the sentence is "The pumps failed.", and the box at a gap names every mechanism's causes (4.5).
- **A sensor counts only while it worked.** One that failed or was lost before the event doesn't show it. The two seconds after a burst are not evidence.
- **The gauges on the tanks need no power** (BEN 1.8). The camera of the stand reads them. So they count as seen: they give a number, coarse as it is, and have no strip.
- **A reading at the end of its scale** says so. `{value}` is then "more than 20 bar, the end of its scale".

A flight has the same table with more rows and one more condition: the reading has to reach the agency. The stage that builds a family of flights adds its rows, with the letters of PRE-M10 as the rule.

## 4.5 Where it ends

A branch of the trace ends in one of five ways.

| End | What stands there |
|---|---|
| **An origin** | The event has no cause with a share of 10% or more. Its category stands beside it: design, build, procedure, command, environment or earlier damage |
| **A gap** | A hatched, open box: **"Unknown beyond this point."** Below it the two lists |
| **Lost contact** | "Contact was lost at 09:14:22. The last report shows nothing wrong." or the last event it does show |
| **Many small causes** | The parents shown make up less than 70% of the sum, and each of the rest is under a tenth: "Many small causes, none above a tenth". This goes before "an origin" where both would fit |
| **As planned** | With every cause at its reference the limit would have been reached too, so no cause has a share: "This would have happened even as planned" (4.8). This goes before "an origin" |

**Which category an origin has:** `decision/design` and `decision/block-frozen` are design. `ground-work/built` is build. `decision/procedure`, `decision/plan`, and a `command/by-procedure` or `abort/by-rule` without a parent are procedure. `command/by-hand`, `slip`, `gate` and `abort/by-hand` are command. Types 36 to 39 are environment. Any other `ground-work`, and use from earlier tests, is earlier damage.

**At a gap** the box carries two lists. Both are read from the public table below and from what the player can already see, never from the hidden log.

1. **What would have shown more.** For each possible direct cause of the event above the gap, the readings of 4.4 that would show it and that weren't there: not fitted, or known to have stopped. Each is named as the player knows it: "Pump speed. This engine carried no such sensor." or "Pump speed. The sensor stopped at 12.1 s." Until the inspection is done, it stands first if the wreck can show one of these causes: "The inspection, on 8 January." If nothing is left to name, one sentence stands there: "Every reading that could show more was carried, and showed nothing." It says the same when a sensor stood still and nobody knows it.
2. **What could have caused it.** Every event of this test, and everything that still stood from before it, that the player can see, that comes before the gap's child and that can be reached from it in the public table, in one step or several. Each keeps its own sentence and its strip. An order, a setting or a load that stands at its reference (4.8) isn't listed, because it can have no share in what happened. If there is none, the line is left out. Of more than 200, the latest 200 stand there (5.6), and a line says that there are earlier ones.

The words above the second list are "On record, and able to cause this:". They are true of an innocent event too, and nothing in the box ranks the entries: they stand in the order of time.

**The second list may not tell which entry is guilty.** The World holds on to a true cause because something links to it, and lets go of an innocent event. A list made from whatever the World still holds would name the guilty chug of an earlier firing and leave out the innocent one. So it takes only what is there for guilty and innocent alike:

- **From this test:** the latest events that an open test keeps ([technical design 04, section 2](../../tech/04-saves-and-replay.md)). An older one that stays only because of a link isn't listed.
- **From before it, what still stood when the test began:** the decisions and the work on the ground that made the units, the stand and the plan what they were, and every open state of 3.6, such as a stuck valve that nobody had repaired.
- **Earlier use of a unit is one line for all its tests:** "Earlier use: 12 firings, 360 s in all." Its event is the end of the latest of them. It names no single firing, also when one of them passed a limit, and it doesn't read which uses the unit's counters hold on their own, because they are chosen by what was truly used up. Beside the line stands the way to the unit's page (6.5) and from there to every firing, with each limit that was seen to be passed.
- **After the result is kept,** entries leave the list as the trace grows. Only something that stands in a unit can join it: a broken part, or a finding of the inspection. If a loss is found so late that the events of its test are gone, the list holds what stood from before and says that the rest is on the page of the test.

The page of a test without an Inquiry makes its list from the history, by the same rule.

**The public table for the Stand.** It is the cause column of [the failure table](../../simulation/10-failures-and-reliability.md#7-failure-mode-table), spelled out in events. A weak unit and a flaw of the design can stand behind every failure of a part, because each part has a strength of its own.

| Event | Possible direct causes |
|---|---|
| `engine-part-failed/F01` | `engine-limit/wear`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F02` | `engine-limit/turbine-temp`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F03` | `engine-limit/pump-speed`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F05` | `instability`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F06` | `engine-limit/throat-wall`, `load-over-strength/wall-strength`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F07` | `engine-started/spiked`, `ground-work/built`, `decision/block-frozen` |
| `engine-part-failed/F09` | `engine-limit/separation`, `ground-work/built`, `decision/block-frozen` |
| `engine-started/did-not-light` | `valve-failed`, `ran-out/dry`, `ran-out/line-empty`, `command/igniter_delay`, `command/oxygen.feed_valve`, `command/alcohol.feed_valve`, `ground-work/built`, `decision/block-frozen` |
| `engine-started/spiked` | `command/igniter_delay`, `valve-failed`, `decision` |
| `engine-stopped` | `command`, `ran-out/dry`, `ran-out/line-empty`, `engine-limit/turbine-gas`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `engine-part-failed` |
| `engine-limit/pump-speed` | `ran-out/dry`, `ran-out/line-empty`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `command/throttle` |
| `engine-limit/throat-wall` | `command/throttle`, `command/mixture_trim`, `decision`, `ground-work/built`, `decision/block-frozen` |
| `engine-limit/turbine-temp` | `command/throttle`, `decision`, `ground-work/built`, `decision/block-frozen` |
| `engine-limit/turbine-gas` | `command/throttle`, `decision` |
| `engine-limit/chug` | `command/throttle`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `decision`, `ground-work/built` |
| `engine-limit/oxygen-suction` | `tank-pressure`, `ran-out/line-empty`, `command/oxygen.gas_setting`, `command/oxygen.gas_supply`, `command/oxygen.feed_valve`, `decision` |
| `engine-limit/fuel-suction` | `tank-pressure`, `ran-out/line-empty`, `command/alcohol.gas_setting`, `command/alcohol.gas_supply`, `command/alcohol.feed_valve`, `decision` |
| `engine-limit/separation` | `command/throttle`, `decision` |
| `engine-limit/wear` | `engine-stopped`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `engine-limit/chug`, `ground-work/built`, `decision/block-frozen` |
| `instability` | `decision`, `command/throttle`, `command/mixture_trim`, `ground-work/built`, `decision/block-frozen` |
| `ran-out/dry` | `decision`, `ground-work/loaded`, `leak-or-fire/leaks` |
| `ground-work/loaded` | `decision`, `command/oxygen_load`, `command/alcohol_load`, `command/oxygen_fill`, `command/alcohol_fill` |
| `ran-out/line-empty` | `command/oxygen.feed_valve`, `command/alcohol.feed_valve`, `valve-failed` |
| `tank-pressure` | `command/oxygen.gas_setting`, `command/oxygen.gas_supply`, `command/oxygen.vent`, `command/alcohol.gas_setting`, `command/alcohol.gas_supply`, `command/alcohol.vent`, `command/oxygen_drain`, `command/alcohol_drain`, `ground-work/loaded`, `valve-failed`, `leak-or-fire/leaks`, `decision` |
| `load-over-strength/wall-strength` | `decision`, `command/throttle`, `ground-work/built`, `decision/block-frozen` |
| `load-over-strength/skin` | `tank-pressure`, `decision`, `ground-work/built`, `decision/block-frozen` |
| `load-over-strength/outside-pressure` | `tank-pressure`, `ground-work/built`, `decision/block-frozen` |
| `leak-or-fire/exploded` | `engine-part-failed`, `load-over-strength/skin` |
| `leak-or-fire/leaks`, `leak-or-fire/burns` | `engine-part-failed`, `load-over-strength/skin`, `valve-failed`, `ground-work/built`, `decision/block-frozen` |
| `valve-failed` | `engine-limit/chug`, `engine-stopped`, `ground-work/built`, `decision/block-frozen` |
| `sensor-failed` | `ground-work/built`, `engine-part-failed` |
| `command` | `decision` |
| `command/engine.shutdown` | `abort`, `decision` |
| `command/by-rule` | `band-left` |
| `abort/by-rule` | `band-left`, `ground-work/inspected` |
| `band-left` | `engine-started/spiked`, `engine-limit/pump-speed`, `engine-limit/throat-wall`, `engine-limit/turbine-temp`, `engine-limit/chug`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `engine-limit/separation`, `engine-limit/wear`, `instability`, `tank-pressure`, `ran-out/dry`, `ran-out/line-empty`, `valve-failed`, `sensor-failed`, `command`, `decision` |

- **A failure whose mechanism isn't known yet** takes the causes of every mechanism its part can have, by the table of parts in document 10 (FLR-M5) and the two kinds of wear F01 and F02. That holds for both lists: without it, the box would tell what the sentence leaves open.
- **For `band-left`** the first list names only readings that show one of these events for the same part or for one that feeds it, because a list of twenty sensors helps nobody.

**What a gap costs to close** stands beside the reading: "Fit one: 8 h, half a day." That is the job `fit_sensor` (BEN 1.4, 5.7).

**A replica test** can close a gap afterward (PRE-M11): one candidate from the second list, or a cause from the public table that left no event, is built into another unit or into a test on the stand, and fired. The candidate is confirmed if it lies anywhere behind the gap on the true chain and every link between is one that the walk may follow: a share of 10% or more, and of any kind but `ends` (3.5). It then joins the trace. The steps between stay a gap, and the trace says so: "{Candidate}. How it led to this isn't known." The line for earlier use is confirmed if any of the tests that it stands for lies there, and it stays one line. If a candidate doesn't lie there, it is struck off and stays in the list, crossed out. What the replica measured is printed as the replica's. Its hours are those of the test it is, and the Commit names them. At the Stand no replica is offered: engine number 8 with one more sensor is the better experiment and costs no more. Replicas come with the whole Record (production plan, `release/record`).

## 4.6 The sentences

Each sentence is chosen by type, word and quantity, and filled from the observation (3.2). For the Stand these are the sentences in Plain wording. They live in `packs/base/text/stand`, and where they differ from the last column of PRE-M10, these are used. Types that the Stand doesn't have keep PRE-M10's until their stage writes them.

| Event | Sentence |
|---|---|
| `decision/plan` | The plan said: {shown as} {value}. The default is {expected}. |
| `decision/design` | The design has {phrase with value}. {Block it came from} has {phrase with expected}. |
| `decision/procedure` | A line of the Procedure was changed. It said: {line before}. It says: {line now}. |
| `decision/block-frozen` | A flaw in the design of the {part}. Every unit of {block} has it. |
| `command/by-procedure` | By Procedure, {what was done}. |
| `command/by-hand` | By hand, {what was done}. |
| `command/by-rule` | By a rule of the Procedure, {what was done}. |
| `band-left/past-rule`, no value | {Channel} gave no valid reading for 2 s, and its rule gave up. |
| `band-left/past-rule` | {Channel} read {value}. The rule's limit is {limit}. |
| `band-left` | {Channel} read {value}. The band ended at {limit}. |
| `abort/by-rule` | A rule of the Procedure stopped the test: "{its words}". |
| `abort/by-rule`, by an inspection | The test ended before its first job, because {unit} can't be fired. |
| `abort/by-hand` | The test was stopped by hand. |
| `gate/go-past-limit` | The go was given with this past its limit: {shown as}, {value} of {limit}. |
| `engine-started/lit` | The engine lit {value} s after the order. |
| `engine-started/did-not-light` | The engine did not light. |
| `engine-started/spiked` | The chamber pressure jumped to {value} on starting. The limit is {limit}. |
| `engine-stopped` | The engine stopped after {value} of a planned {expected}. |
| `engine-stopped` of an earlier test | Earlier use: {number} firings, {time} in all. |
| `engine-limit/pump-speed` | The pumps raced to {value}. They are built for {limit}. |
| `engine-limit/throat-wall` | The throat wall reached {value}. Its limit is {limit}. |
| `engine-limit/turbine-temp` | The gas at the turbine reached {value}. Its limit is {limit}. |
| `engine-limit/turbine-gas` | The peroxide for the turbine ran out. |
| `engine-limit/chug` | The pressure drop at the injector was too small for a steady flame, and the engine chugged. |
| `engine-limit/oxygen-suction` | The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. |
| `engine-limit/fuel-suction` | The pressure at the inlet of the alcohol pump fell to {value}. The pump needs {limit}. |
| `engine-limit/separation` | The nozzle began to shake, as it does when the jet leaves its wall. |
| `engine-limit/wear` | The pumps shook at {value}, as a worn bearing does. |
| `engine-part-failed`, mechanism known | The sentence of 3.8. |
| `engine-part-failed`, not known | The {part} failed. |
| `instability` | The chamber rang at {value}. |
| `tank-pressure/above` | The pressure in the {tank} rose to {value}. Its limit is {limit}. |
| `tank-pressure/below` | The pressure in the {tank} fell to {value}. It should have held {expected}. |
| `ran-out/dry` | The {tank} ran dry {value} before the planned end. |
| `ran-out/line-empty` | The line from the {tank} ran empty. |
| `leak-or-fire/leaks` | The {part} leaked. |
| `leak-or-fire/burns` | The {part} burned. |
| `leak-or-fire/exploded` | The {part} exploded. |
| `load-over-strength/wall-strength` | The coolant pushed the throat wall in. It pressed with {value}, and the wall is rated for {limit}. |
| `load-over-strength/skin` | The skin of the {tank} opened. The gas pressed with {value}, and the skin is rated for {limit}. |
| `load-over-strength/outside-pressure` | The outside air crushed the {tank}. |
| `valve-failed/stuck` | The {part} stuck {open or shut} when it was ordered to {detail}. |
| `valve-failed/leaks` | The {part} leaked while it was shut. |
| `valve-failed/slow` | The {part} moved slowly when it was ordered to {detail}. |
| `sensor-failed` | {Channel} read {value} while the readings beside it gave {expected}. |
| `ground-work/built` with a flaw | A flaw in the {part} of this unit, from when it was built. |
| `ground-work/built` with less strength or life | The {part} of this unit held less than most. |
| `ground-work/loaded` | {Value} of {contents} was loaded. |
| `ground-work/inspected` with more wear than expected | The inspection of {firing} read more wear at the {part} of {unit} than expected: {value} rated lives, where {expected} was believed. |
| `ground-work/inspected` with a loss | The inspection of {firing} found the {part} of {unit} broken. |

- **`{what was done}`** is a phrase that the text pack holds for each control, for a switch one for each of its states: "the oxygen tank's vent was opened", "the engine was stopped", "the throttle was set to 0.70", "the igniter was set to 0.12 s after the propellant".
- **`{phrase with …}`** is one for each value of a design, with a place for the number or the name: "a wall of steel", "injector holes of 2.5 mm", "a nozzle with area ratio 12", "a relief valve that opens at 8 bar". `{shown as}` is the name on the Bench in lower case.
- **A number nobody read is left out with its sentence.** If the skin was found torn but no gauge read the pressure, the sentence ends after "opened".
- **A limit that may not be printed** (3.2) takes its clause or sentence with it: "The pumps raced to 12,310 rpm." and nothing about a limit.
- **`{limit}` for the unit's own limit** (3.2) is printed only after an inspection measured it, and then as a sentence of its own: "This one gave way at {limit}."
- **An order that did what it always does.** Where a comparison is only yes or no, an order given as planned can stand on a chain (4.8). One sentence follows it: "The order was as planned. The hardware was already damaged." No such case exists at the Stand.
- **Numbers are rounded** as in the Working wording (interface direction, 2.3).

**An origin has a second form,** for a sentence that begins "It began with" (5.7):

| Origin | Second form |
|---|---|
| `decision/plan` | the plan: {shown as} {value}, where the default is {expected} |
| `decision/design` | the design: {phrase with value}, where {block it came from} has {phrase with expected} |
| `decision/procedure` | a changed line of the Procedure: {line now} |
| `decision/block-frozen` | a flaw in the design of the {part} |
| `command/by-hand` | an order by hand: {what was done} |
| `command/by-procedure` | a line of the Procedure: {what was done} |
| `gate/go-past-limit` | a go with {shown as} past its limit |
| Earlier use | earlier use: {number} firings, {time} in all |
| `ground-work/built` with a flaw | a flaw in the {part} of this unit |
| `ground-work/built` with less strength or life | a unit whose {part} held less than most |
| `ground-work/loaded` | the load: {value} of {contents} |

## 4.7 The Last Good Moment

PRE-M12 defines it and how it is found: the latest moment at which an action that the test itself offered would still have avoided the loss, on the truth, to 0.05 s. Each outcome with a loss has its own.

**For a firing the actions are** three: not beginning the count, a no-go at the gate at its end, and **the stop**, which is the Procedure's own ending (`on abort`, by the command `AbortRun`), run early: the engine off, feed valves shut, gas off, vents open, drains shut. The stop can be ordered at any time after the first go, during the count too. "Avoided" means that no unit is lost.

**A trace of an outcome under severity 3 has no Last Good Moment,** because nothing was lost.

**Three times stand together** on the test's strip of time and below it (PRE-M12):

| | Words |
|---|---|
| The first sign | The first observation of an event on the shown chain with severity 1 or more, or the first time that a reading left its band on a channel that 4.4 names for an event of the shown chain, whichever is earlier. A sensor that was off from the start and has nothing to do with the chain is no sign |
| **The Last Good Moment** | With the action that would have worked: "Stopping the engine" or "No go at the gate" |
| The last gate | The last Commit Gate at which a no-go would have saved it, with its name and time |

**First stands what was known before.** If a line of the Margin Sheet on the shown chain was past its limit at a gate (`gate/go-past-limit`), the words of the Bench for it come first: "The plan showed this before the firing: the oxygen tank runs dry 59 s after the start." A dry tank belongs to `left`, a spike to `chamber-pressure`, a ringing chamber to `tone`.

**Then comes the time there was to act,** between the first sign and the Last Good Moment. A person needs 1.0 s from a sign to an order. A rule in a Procedure needs one step of the simulation and the time for which the rule itself asks a limit to be passed. The travel time of the signal is added both ways. The 1.0 s is Tuned and the simulation team agrees with it. It fits an alarm that is expected and has one planned answer, and it is the same for everybody, because how fast a certain person reacts is hidden truth.

| Time to act | Sentence |
|---|---|
| 1.0 s or more | There were {time} to act in. |
| 0.05 s to 1.0 s | There were {time} to act in. That is too short for a person. A rule in the Procedure could have done it. |
| Less, or the sign came later | During the firing nothing showed it in time. If the plan hadn't shown it either: "No action could have been expected." |

A steel wall passes its limit some ten seconds before it burns through. A tank whose gas is shut off loses pressure for seconds before it is crushed. A dry tank gives no time at all: the turbine valve of this engine is too slow (PRP-M7), so the Last Good Moment lies before the tank is dry, and what showed it was the plan.

**Lessons from before the test** stand apart, under "Before the firing" (PRE-M12): each `decision` and `ground-work` on the shown chain, latest first, that would have avoided the loss if it had been at its reference. "With the default of 30 s, the engine would have been whole."

**"Rehearse from here"** stands beside the Last Good Moment from the stage on that brings the Simulator, which is the Seat (GDD 12.3). At the Stand its place is empty. When it comes:

- The replay starts from the copy just before the Last Good Moment, with the revealed causes at their true values and everything else as the agency believes it, and is labeled a rehearsal (PRE-M12, GDD 5.10).
- **The first replay runs without a change.** If it fails like the test, the player makes the one change and runs it again. If it doesn't fail, the chain is incomplete, and the game says so in words: "With everything the trace found, this doesn't happen. Something is still missing."

## 4.8 What each cause was worth

Two figures answer that. The **share** is stored in the link when the event is logged, and decides what the walk follows (4.3). The **statement** is made after the test has ended, by flying it again.

**Both compare with the same references,** or two programs would share out the blame differently. The reference is also what `expected` holds in an event of type 44:

| Origin | Its reference |
|---|---|
| A value of a plan | Its default in the Procedure, as the version that was run states it |
| A value of a design | Its value in the block the draft came from. For a design that came from none, the family's default |
| A line changed in a Procedure | The Procedure it was copied from |
| An order by hand | No order: the Procedure's own value at that moment |
| A unit's own limit, life or offset | The center of the belief before the test |
| Earlier use | What the plans of those tests said they would use, but no more than the limit of the counter's line allows, for the bearings 0.8 rated lives. If the plans add up to more than that, each one's reference is cut in the same proportion |
| Weather, space, a hit | The forecast, or no hit |
| A choice that was `waiver` or `inquiry-closed` | Not tested. It is listed as a lesson from before the test |

**The share** is PRE-M10's: the part that a parent has in the change of $M$, the logarithm of load over strength, between reference and what was, averaged over all orders of changing the inputs. Its inputs are those of the comparison that made the event. What isn't at an origin is compared like this: an input that an event of this same test has set, such as the pressure of a tank whose vent was opened, has as its reference what it was just before that event. An event that only says that a quantity left its range (types 3 and 6) has set nothing itself. Its quantity has as its reference what it was before the first cause of that event, or the default where that cause is a value of the plan or of a design. A tank that was planned at 7.5 bar and burst at 5.1 is compared with the default of 2.2 bar, and not with the 4.8 bar at which it passed its limit. Against 4.8 bar the pressure would have next to no share, and the trace would leave out the plan. So a share needs no second run. For a value of a design the design function works out the load for the reference block. A load of propellant changes the pressure of the gas above it by the space that it leaves: the same gas, in the space over the load at its reference.

- **We don't measure against the plan.** Nearly every way to break the supplied engine is planned: 70 s were ordered and 70 s would have run. Against the plan there would be nothing to explain.
- **An order, a value or a load at its reference** has a share of 0. The plan that ran 70 s on the supplied load has one origin and not two, because the load was at its default. If both the load and the duration had been changed, both would stand there.
- **When the limit would have been reached with every input at its reference too,** there is nothing to share out, and all shares are 0 (PRE-M10). The branch ends "as planned". A draft that came from a block with a wall of steel, and still has it, is such a case: that block would have burned through as well.
- **Where a comparison is only yes or no,** every parent has an equal part, also one at its reference (PRE-M10). At the Stand every comparison is of numbers.
- **Uses of one counter are one branch,** with the sum of their shares: "Earlier use: 12 firings, 360 s in all." The numbers come from the unit's tests. One that used over a tenth more than its plan is a branch of its own only if what made it so was seen, such as a chug in that firing. Otherwise it stands in the line with the rest, because no reading told that this firing cost more than another.

An example of the last. A bearing is expected to last 2.9 rated lives. One unit's gives up after eight firings, at 1.72. The use past the limit of 0.8 is ln(1.72/0.8) = 0.77 of the change, the weak bearing is ln(2.9/1.72) = 0.52 of it. So earlier use has 59% and the build 41%, and both are shown. A bearing that lasts for sixteen firings was a strong one, and only the use is shown.

**The statement.** When the test has ended, the shown origins are tried with and without each other, at most the five with the largest shares, in at most 31 runs (PRE-M11). The wording follows PRE-M11's table and stands at the origin:

| Result | Words at the origin |
|---|---|
| Without it, no loss | Without this, it would not have happened. |
| It alone brings the loss | This alone was enough. |
| Both of the above | Without this, it would not have happened, and this alone was enough. |
| The smallest groups that must go together | At least one of these was needed: {origins}. |
| None of these | This contributed. |
| Every origin at reference still brings the loss | This would have happened even as planned. |

The word "probably" is added when PRE-M11 asks for it.

## 4.9 What the player can do next

An explanation that leads nowhere is a wall. Under every end of a trace stand the ways to go on from exactly there. Each names a place and a value and never a better number, because finding that is the game.

| End | Offered |
|---|---|
| An origin in a design | "Open the draft" at the Bench, with that value selected |
| An origin in a plan or Procedure | "Open the plan", with that value selected, or the line of the Procedure |
| An order by hand | "Open the orders" of the firing (1.4), at that moment |
| A build | "Order a unit" at another quality level, "Inspect the others": the block's units on hand with the hours it takes |
| Earlier use | "Open the unit": its biography (6.5). "Mount another": the units on hand |
| Weather | "Open the gate" with the limit that let it pass |
| As planned | "Open the draft" at the Bench, with the line of the Margin Sheet for this limit selected. For a limit that has no line, "Open the plan" |
| A gap | "Fit this sensor" to a unit on hand, or into the draft, with its hours and days |
| Any, if there is a Last Good Moment | "Rehearse from here", from the Seat on |
| Any of severity 3 or more | "Close the Inquiry" (5.4) |

## 4.10 Where it stands on the page

The page of a test holds, from top to bottom: its head (1.4), the Call (2.4), the strip of time with its marks, the trace, and the traces of all readings. For a window of 1280 by 720 points at text size 1:

- The chain runs down the left half, latest event at the top. Its head, the outcome, stays in view while the rest scrolls. A second outcome has a chain of its own below the first.
- The right half holds the strip of the selected link, large enough to read, and below it who saw it.
- The two lists of a gap and the offers of 4.9 stand in the chain itself, where the question arises.
- Everything the page shows can be read by a program without drawing it: for each link its event, the child it explains, kind, share, observers, sentence, and for each end its kind, both lists and its offers. The checks of [document 7](07-checks-and-open-points.md) read that.

## 4.11 The supplied engine, broken in fifteen ways

The traces below are printed by [our script](checks/check_traces.py) from the tables of this document and the chains of BEN 5.6, with the sensors as supplied and the inspection done. Numbers in braces come from the firing.

<!-- traces: written by checks/check_traces.py -->

| Way | The trace, from the outcome back | Ends at |
|---|---|---|
| Throttle 0.70 | The pressure drop at the injector was too small for a steady flame, and the engine chugged. *(Chamber pressure)*<br>By Procedure, the throttle was set to 0.70. *(the log of orders)*<br>The plan said: throttle 0.70. The default is 1.00. *(the plan)* | procedure |
| 70 s with the supplied load | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The oxygen tank ran dry 11 s before the planned end. *(Level)*<br>The plan said: run for 70 s. The default is 30 s. *(the plan)* | procedure |
| 800 kg of alcohol, 45 s | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The alcohol tank ran dry 6 s before the planned end. *(Level)*<br>800 kg of alcohol was loaded. *(the stand's record)*<br>The plan said: run for 45 s. The default is 30 s. *(the plan)*<br>The plan said: alcohol loaded 800 kg. The default is 1,200 kg. *(the plan)* | procedure |
| Igniter 0.12 s late | The engine exploded. *(seen from the stand)*<br>The chamber burst on starting. *(Chamber pressure)*<br>The chamber pressure jumped to {value} on starting. The limit is {limit}. *(Chamber pressure)*<br>By Procedure, the igniter was set to 0.12 s after the propellant. *(the log of orders)*<br>The plan said: igniter 0.12 s. The default is −0.20 s. *(the plan)* | procedure |
| Oxygen tank at 1.05 bar | The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. *(Oxygen pump inlet)*<br>By Procedure, the oxygen tank was set to 1.05 bar. *(the log of orders)*<br>The plan said: oxygen tank pressure 1.05 bar. The default is 2.4 bar. *(the plan)* | procedure |
| Alcohol gas supply off at ignition | The outside air crushed the alcohol tank. *(seen from the stand)*<br>The pressure in the alcohol tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>By hand, the alcohol tank's gas supply was turned off. *(the log of orders)* | command |
| Oxygen feed valve shut after 10 s | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The line from the oxygen tank ran empty. *(Oxygen pump inlet)*<br>By hand, the oxygen tank's feed valve was shut. *(the log of orders)* | command |
| Oxygen vent open after 10 s | The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. *(Oxygen pump inlet)*<br>The pressure in the oxygen tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>By hand, the oxygen tank's vent was opened. *(the log of orders)* | command |
| Alcohol drained with vent shut and gas off | The outside air crushed the alcohol tank. *(seen from the stand)*<br>The pressure in the alcohol tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>By hand, the alcohol tank's vent was shut. *(the log of orders)*<br>By hand, the alcohol tank's drain was opened. *(the log of orders)* | command |
| One engine fired until its bearing fails | A bearing of the pumps wore out. *(Chamber pressure)*<br>The pumps shook at {value}, as a worn bearing does. *(Vibration)*<br>Earlier use: 12 firings, 360 s in all. *(Chamber pressure)*<br>The pumps of this unit held less than most. *(found at the inspection)* | earlier damage, build |
| Holes of 2.5 mm | The chamber rang until its wall burned through. *(Chamber pressure)*<br>The chamber rang at {value}. *(Vibration)*<br>The design has injector holes of 2.5 mm. Block 1 has injector holes of 5.0 mm. *(the design)* | design |
| A wall of steel | The chamber wall burned through at the throat. *(Chamber pressure)*<br>The throat wall reached {value}. Its limit is {limit}. *(Throat wall)*<br>The design has a wall of steel. Block 1 has a wall of nickel. *(the design)* | design |
| A wall of 1.2 mm | The chamber wall burned through at the throat. *(Chamber pressure)*<br>The coolant pushed the throat wall in. It pressed with {value}, and the wall is rated for {limit}. *(Alcohol pump outlet)*<br>The design has a throat wall of 1.2 mm. Block 1 has a throat wall of 2.5 mm. *(the design)* | design |
| A bell with area ratio 12 | The nozzle was shaken apart by a jet that had left its wall. *(Chamber pressure)*<br>The nozzle began to shake, as it does when the jet leaves its wall. *(Vibration)*<br>The design has a nozzle with area ratio 12. Block 1 has a nozzle with area ratio 4. *(the design)* | design |
| An alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar | The alcohol tank exploded. *(seen from the stand)*<br>The skin of the alcohol tank opened. The gas pressed with {value}, and the skin is rated for {limit}. *(found at the inspection)*<br>The design has a barrel skin of 0.4 mm. Block 2 has a barrel skin of 1.6 mm. *(the design)*<br>The pressure in the alcohol tank rose to {value}. Its limit is {limit}. *(Gas pressure)*<br>The design has a relief valve that opens at 8 bar. Block 2 has a relief valve that opens at 2.7 bar. *(the design)*<br>The plan said: alcohol tank pressure 7.5 bar. The default is 2.2 bar. *(the plan)* | design, procedure |

<!-- end -->

**What may differ from one campaign to the next,** because units differ. A program is right with any of these:

- **70 s with the supplied load:** either tank can be the first to run dry. The supplied loads end within a few hundredths of a second of each other, and a unit's own mixture moves that by more.
- **Oxygen tank at 1.05 bar, and the oxygen vent:** in about every second unit the pressure sinks so far that the engine chugs as well (BEN 5.6). The chugging then stands on top, because the lost suction is its cause. Without `oxygen_inlet` it has a gap below it.
- **Alcohol gas supply off:** if the pumps race after the tank is gone, their burst stands on top of the crushed tank. The free part is the tank all the same.
- **The steel tank:** about one barrel in twenty opens before the gas alone passes the rated pressure (BEN 5.6). Its trace has no sentence about the pressure in the tank, and the plan stands right below the opened skin.
- **Many firings:** the number of firings, and whether the earlier use, the weak unit or both have a share of a tenth or more (4.8).
- **Any way:** a branch "The {part} of this unit held less than most" is added when that has a share of a tenth or more and the inspection says so.

**What a missing sensor does.** The same script takes off one kind of reading at a time and asks again. A row is missing where no single reading that can be left off opens a gap, because another reading, the plan or the wreck shows the same.

<!-- missing: written by checks/check_traces.py -->

| Way | Taken off | What stays above the gap | The first list of the box | The second list |
|---|---|---|---|---|
| 70 s with the supplied load | `pump_speed` | The pumps raced and burst. | Pump speed | The plan said: run for 70 s. The default is 30 s. The oxygen tank ran dry 11 s before the planned end. |
| 800 kg of alcohol, 45 s | `pump_speed` | The pumps raced and burst. | Pump speed | The plan said: alcohol loaded 800 kg. The default is 1,200 kg. The plan said: run for 45 s. The default is 30 s. 800 kg of alcohol was loaded. The alcohol tank ran dry 6 s before the planned end. |
| Oxygen feed valve shut after 10 s | `pump_speed` | The pumps raced and burst. | Pump speed | By hand, the oxygen tank's feed valve was shut. The line from the oxygen tank ran empty. |
| One engine fired until its bearing fails | `vibration` | A bearing of the pumps wore out. | Vibration | Earlier use: 12 firings, 360 s in all. The pumps of this unit held less than most. |
| A wall of steel | `throat_wall_temp` | The chamber wall burned through at the throat. | Throat wall | The design has a wall of steel. Block 1 has a wall of nickel. |
| A bell with area ratio 12 | `vibration` | The nozzle was shaken apart by a jet that had left its wall. | Vibration | The design has a nozzle with area ratio 12. Block 1 has a nozzle with area ratio 4. |

No single reading opens a gap in: throttle 0.70; igniter 0.12 s late; oxygen tank at 1.05 bar; alcohol gas supply off at ignition; oxygen vent open after 10 s; alcohol drained with vent shut and gas off; holes of 2.5 mm; a wall of 1.2 mm; an alcohol tank of steel with a barrel of 0.4 mm and a relief valve at 8 bar, set to 7.5 bar.

What else a missing reading can do:

- **Oxygen tank at 1.05 bar, without `oxygen_inlet`:** nothing shows that anything passed a limit. The test has no outcome. The page says that the plan was past this limit and that no sensor read it (1.4).
- **Oxygen vent open after 10 s, without `oxygen_inlet`:** the trace starts lower, at "The pressure in the oxygen tank fell to {value}. It should have held {expected}."

<!-- end -->
