# 4. The Why trace

The Why trace answers one question, asked again and again: what caused that? It starts at what went wrong and walks back, one event at a time, as far as an instrument, a person or a wreck can carry it. Then it says that it doesn't know. It never guesses (GDD 5.10).

The walk itself is PRE-M11 of [document 15](../../simulation/15-prediction-and-explanation.md). This document says what the player sees, in which words, and exactly which reading shows which event at the Stand.

## 4.1 What stands there before anyone looks

**The free part.** Once a test has gone wrong and something has detected it, the game shows three things, on the Console and on the test's page:

> **Engine number 7, pumps. 59.1 s after the start.**
> The engine is gone. Every channel was recorded.

- **The unit and the part,** by the subsystem's name in the family file (BEN 3.1, 4.1). Not the mechanism: that is the first answer of the trace.
- **The moment,** counted from the start command at the Stand, from liftoff in a flight, and as a date in a long mission. It is the first observation of the failure.
- **What was lost and what was recorded,** in one or two sentences (GDD 9.2). The words are in 5.7.

**Before the player has accepted the result, that is all there is,** with the traces of every reading and their Lines, which the player has just watched. The chain opens when the result is kept (1.2). A rewind has to be a choice between a lost engine and what it can teach, and a player who had already read the answer would only pay for it by being honest (GDD 5.9, 5.15).

On a flight that goes on for days after a failure, the player may keep the loss and open the trace while the flight goes on. The Last Good Moment and the statements about causes (4.7, 4.8) wait until it has ended.

**If nothing has detected the failure, nothing is shown.** If a vehicle has fallen silent, the free part reads "Contact lost" with the time of the last report (PRE-M11).

## 4.2 Where a trace starts

Three definitions, so that every program finds the same event:

1. **The outcome** of a test is the observed event with the highest severity (3.3). Of several with the same, the one with the smallest id. An outcome of severity 0 is none.
2. **The free part** is found by walking back from the outcome while a parent has severity 2 or more and has been observed. Where two do, the one with the smaller id is followed. The last event reached gives part and moment.
3. **A trace** starts at the outcome. The player can also start one at any observed event of severity 1 or more, and at any reading that left its band: its mark on the strip has the control "Why?".

An engine whose chamber bursts and then explodes has the explosion as outcome and "chamber, 0.4 s after the start" as free part. An engine that chugs and lives has the chugging as outcome, no loss and no Inquiry, and its trace can be asked for just the same.

## 4.3 Walking back

The trace is a chain drawn from the outcome back toward its cause (interface direction, 4.5). At first it shows the outcome alone, with the control **"Why?"**. Each use opens the next event and gives that one its own "Why?". Beside the chain stands **"Show the whole chain"**, and a setting makes that the usual way. Nothing is spent by either.

We open it one step at a time because each answer is the next question. A chain of five links read at once is a diagram. Read one by one, it is an explanation, and the place where it stops is an answer too.

**Each link shows:**

| Part | Example |
|---|---|
| The time | 59.0 s |
| One sentence (4.6) | The pumps raced to 12,490 rpm. They are built for 11,930 rpm. |
| Who saw it | Pump speed |
| The strip of that reading, from 5 s before to 1 s after, with its Line, its band and a mark at the moment | |
| The word that joins it to the event below | *because* |

- **The joining word** comes from the kind of the link: "because" for `caused`, "made possible by" for `enabled`, "with a part from" for `contributed`, "ordered by" for `commanded`.
- **Several observers:** the first by id is named, the others are listed when the player asks who saw it.
- **A person, a record or a wreck** stands where the instrument stands otherwise: "Seen from the stand", "Build record", "Found at the inspection, 11 January".
- **A fork** has one branch for each parent with a share of 10% or more. The largest comes first, at most five are drawn, and the rest is one line: "and 3 smaller ones". Shares are printed only where the cause is a sum (wear, dose, fatigue, a burn's shortfall), as "57% of what went beyond the plan". On other links the wording of 4.8 says how much each mattered.
- **An event with two children** is drawn once.
- **The three wordings** (interface direction, 3.1): Plain is the sentence. Working adds the strip with the live value, the plan and the gap. Raw adds the row of the log as it is stored, but only fields that may be printed (3.2).

## 4.4 Which reading shows which event

An event stands in the trace only if one of these saw it. For the Stand, this table is complete and replaces the general column of PRE-M10. The names are channels of BEN 3.9 and 4.8. "{tank}" is the tank in question, "{side}" is `oxygen` or `fuel`.

| Event | During the firing, any one of | After `inspect` |
|---|---|---|
| `engine-started/lit`, `engine-started/did-not-light` | `chamber_pc`; seen | |
| `engine-started/spiked` | `chamber_pc` | |
| `engine-stopped` | `chamber_pc`; seen | |
| `engine-limit/pump-speed` | `pump_speed` | |
| `engine-limit/throat-wall` | `throat_wall_temp` | |
| `engine-limit/turbine-temp` | `turbine_temp` | |
| `engine-limit/chug` | `oxygen_manifold`, `fuel_manifold` | |
| `engine-limit/oxygen-suction` | `oxygen_inlet` | |
| `engine-limit/fuel-suction` | `fuel_inlet` | |
| `engine-limit/separation` | `vibration` | |
| `engine-limit/wear` | `vibration` | |
| `engine-limit/turbine-gas` | `peroxide_level` | |
| `engine-part-failed` | `chamber_pc`; seen | yes |
| `instability` | `vibration` | yes |
| `tank-pressure` | `{tank}.gas_pressure`, `{tank}.gas_gauge` | |
| `valve-failed` | the position reading of that valve | yes |
| `ran-out/dry` | `{tank}.level` | |
| `ran-out/line-empty` | `{side}_inlet`, `{side}_flow` | |
| `leak-or-fire/leaks`, `leak-or-fire/burns`, `leak-or-fire/exploded` | seen | yes |
| `load-over-strength/wall-strength` | `fuel_pump_outlet` | yes |
| `load-over-strength/skin` | `{tank}.shell_strain` | yes |
| `load-over-strength/outside-pressure` | seen | yes |
| `sensor-failed` | another reading of the same quantity | yes |
| `command`, `gate`, `phase` | known when made | |
| `decision`, `ground-work` | on record | |
| `decision/block-frozen`, `ground-work/built` | | yes |

- **"Seen"** is what the people and the camera at the stand see of every firing: a flame, its end, a burst, a tank that folds. It costs nothing, needs no sensor and gives no number.
- **After `inspect`** means that the job is done (BEN 5.7), about two days after the firing. The trace then gains what the wreck shows, and says so once on the test's page: "The inspection added two events." Until then a gap that the wreck may close says "The inspection may show more, on 4 January".
- **A build or a frozen block as a cause** says something that no record knew: that this unit was weak, or that the design has a flaw. That takes the opened part. The build itself, with its date and quality level, is on record from the first day and stands in the biography.
- **The name of a mechanism** (3.8) needs more than the sight of a burst engine. It is printed when the part has been inspected, or when the crossing that caused it is itself shown. Until then the sentence is "The pumps failed."
- **A sensor counts only while it worked.** One that failed or was lost before the event doesn't show it. The two seconds after a burst are not evidence.
- **Two gauges and a thermometer need no power** (BEN 1.8) and count as long as someone at the Console can read them.

A flight has the same table with more rows and one more condition: the reading has to reach the agency. The stage that builds a family of flights adds its rows, with the letters of PRE-M10 as the rule.

## 4.5 Where it ends

A branch of the trace ends in one of five ways.

| End | What stands there |
|---|---|
| **An origin** | The event has no cause with a share of 10% or more. Its category stands beside it: design, build, procedure, command, environment or earlier damage |
| **A gap** | A hatched, open box: **"Unknown beyond this point."** Below it the two lists |
| **Lost contact** | "Contact was lost at 09:14:22. The last report shows nothing wrong." or the last event it does show |
| **Many small causes** | The parents shown make up less than 70% of the sum, and each of the rest is under a tenth: "Many small causes, none above a tenth" |
| **As planned** | Every cause was as planned: "This would have happened even as planned" (4.8) |

**Which category an origin has:** `decision/design` and `decision/block-frozen` are design. `ground-work/built` is build. `decision/procedure`, `decision/plan` and a `command/by-procedure` without a parent are procedure. `command/by-hand`, `slip`, `gate` and `abort/by-hand` are command. Types 36 to 39 are environment. Any other `ground-work`, and use from earlier tests, is earlier damage.

**At a gap** the box carries two lists. Both are read from the public table below and from what the player can already see, never from the hidden log.

1. **What would have shown more.** For each possible direct cause of the event above the gap, the readings of 4.4 that would show it and that this unit didn't carry, or that had stopped working. Each is named as the player knows it: "Pump speed. This engine carried no such sensor." If a reading was there and shows nothing, it isn't listed.
2. **What could have caused it.** Every event the player can see that comes before the gap's child and can be reached from it in the public table, in one step or several. Each keeps its own sentence and its strip. If there is none, the line is left out.

The words above the second list are "On record, and able to cause this:". They are true of an innocent event too, and nothing in the box ranks the entries: they stand in the order of time.

**The public table for the Stand.** It is the cause column of [the failure table](../../simulation/10-failures-and-reliability.md#7-failure-mode-table), spelled out in events.

| Event | Possible direct causes |
|---|---|
| `engine-part-failed/F01` | `engine-limit/wear` |
| `engine-part-failed/F02` | `engine-limit/turbine-temp` |
| `engine-part-failed/F03` | `engine-limit/pump-speed` |
| `engine-part-failed/F05` | `instability` |
| `engine-part-failed/F06` | `engine-limit/throat-wall`, `load-over-strength/wall-strength` |
| `engine-part-failed/F07` | `engine-started/spiked` |
| `engine-part-failed/F09` | `engine-limit/separation` |
| `engine-limit/pump-speed` | `ran-out/dry`, `ran-out/line-empty`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `command/throttle` |
| `engine-limit/throat-wall` | `command/throttle`, `command/mixture_trim`, `decision` |
| `engine-limit/chug` | `command/throttle`, `decision` |
| `engine-limit/oxygen-suction` | `tank-pressure`, `ran-out/line-empty`, `command/oxygen.gas_setting`, `command/oxygen.gas_supply`, `command/oxygen.feed_valve`, `decision` |
| `engine-limit/fuel-suction` | `tank-pressure`, `ran-out/line-empty`, `command/alcohol.gas_setting`, `command/alcohol.gas_supply`, `command/alcohol.feed_valve`, `decision` |
| `engine-limit/separation` | `command/throttle`, `decision` |
| `engine-limit/wear` | `engine-stopped`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `engine-limit/chug`, `ground-work/built`, `decision/block-frozen` |
| `engine-started/spiked` | `command/igniter_delay`, `valve-failed`, `decision` |
| `instability` | `decision`, `command/throttle`, `command/mixture_trim`, `ground-work/built` |
| `ran-out/dry` | `decision`, `ground-work/loaded`, `leak-or-fire/leaks` |
| `ran-out/line-empty` | `command/oxygen.feed_valve`, `command/alcohol.feed_valve`, `valve-failed` |
| `tank-pressure` | `command/oxygen.gas_setting`, `command/oxygen.gas_supply`, `command/oxygen.vent`, `command/alcohol.gas_setting`, `command/alcohol.gas_supply`, `command/alcohol.vent`, `command/oxygen_drain`, `command/alcohol_drain`, `valve-failed`, `decision` |
| `load-over-strength/wall-strength` | `decision`, `command/throttle` |
| `load-over-strength/skin` | `tank-pressure`, `decision`, `ground-work/built` |
| `load-over-strength/outside-pressure` | `tank-pressure` |
| `leak-or-fire/exploded` | `engine-part-failed`, `load-over-strength/skin` |
| `command` | `decision` |
| `band-left` | `engine-limit/pump-speed`, `engine-limit/throat-wall`, `engine-limit/chug`, `engine-limit/oxygen-suction`, `engine-limit/fuel-suction`, `engine-limit/separation`, `engine-limit/wear`, `tank-pressure`, `ran-out/dry`, `ran-out/line-empty`, `valve-failed`, `sensor-failed`, `command`, `decision` |

- **A failure whose mechanism isn't known yet** takes the causes of every mechanism its part can have, by the table of parts in document 10 (FLR-M5) and the two kinds of wear F01 and F02.
- **For `band-left`** the first list names only readings that show one of these events for the same part or for one that feeds it, because a list of twenty sensors helps nobody.

**What a gap costs to close** stands beside the reading: "Fit one: 8 h, half a day." That is the job `fit_sensor` (BEN 1.4, 5.7).

**A replica test** can close a gap afterward (PRE-M11): one candidate from the second list, or a cause from the public table that left no event, is built into another unit or into a test on the stand, and fired. The candidate is confirmed if it lies anywhere above the gap on the true chain and every link between is one that the walk may follow: a share of 10% or more, and not of the kind `observed`. It then joins the trace. The steps between stay a gap, and the trace says so: "{Candidate}. How it led to this isn't known." If it doesn't lie there, it is struck off and stays in the list, crossed out. What the replica measured is printed as the replica's. Its hours are those of the test it is, and the Commit names them. At the Stand no replica is offered: engine number 8 with one more sensor is the better experiment and costs no more. Replicas come with the whole Record (production plan, `release/record`).

## 4.6 The sentences

Each sentence is chosen by type, word and quantity, and filled from the observation (3.2). For the Stand these are the sentences in Plain wording. They live in `packs/base/text/stand`, and where they differ from the last column of PRE-M10, these are used. Types that the Stand doesn't have keep PRE-M10's until their stage writes them.

| Event | Sentence |
|---|---|
| `decision/plan` | The plan said: {shown as} {value}. The default is {expected}. |
| `decision/design` | The design says: {shown as} {value}. {Block it came from} says {expected}. |
| `decision/block-frozen` | A flaw in the design of the {part}. Every unit of {block} has it. |
| `command/by-procedure` | The Procedure set {the control} to {value}. |
| `command/by-hand` | {The control} was set to {value} by hand. |
| `engine-started/lit` | The engine lit {value} s after the order. |
| `engine-started/did-not-light` | The engine did not light. |
| `engine-started/spiked` | The chamber pressure jumped to {value} on starting. The limit is {limit}. |
| `engine-stopped/ordered`, `engine-stopped/by-itself` | The engine stopped after {value} s of a planned {expected} s. |
| `engine-limit/pump-speed` | The pumps raced to {value}. They are built for {limit}. |
| `engine-limit/throat-wall` | The throat wall reached {value}. Its limit is {limit}. |
| `engine-limit/chug` | The pressure drop at the injector was too small for a steady flame, and the engine chugged. |
| `engine-limit/oxygen-suction` | The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. |
| `engine-limit/fuel-suction` | The pressure at the inlet of the alcohol pump fell to {value}. The pump needs {limit}. |
| `engine-limit/separation` | The nozzle began to shake, as it does when the jet leaves its wall. |
| `engine-limit/wear` | The pumps shook at {value}, as a worn bearing does. |
| `engine-limit/turbine-gas` | The peroxide for the turbine ran low. |
| `engine-part-failed`, mechanism known | The sentence of 3.8. |
| `engine-part-failed`, not known | The {part} failed. |
| `instability` | The chamber rang at {value}. |
| `tank-pressure/above` | The pressure in the {tank} rose to {value}. Its limit is {limit}. |
| `tank-pressure/below` | The pressure in the {tank} fell to {value}. It should have held {expected}. |
| `ran-out/dry` | The {tank} ran dry {value} s before the planned end. |
| `ran-out/line-empty` | The line from the {tank} ran empty. |
| `leak-or-fire/exploded` | The {part} exploded. |
| `load-over-strength/wall-strength` | The coolant pushed the throat wall in. It pressed with {value}, and the wall is rated for {limit}. |
| `load-over-strength/skin` | The skin of the {tank} opened. The gas pressed with {value}, and the skin is rated for {limit}. |
| `load-over-strength/outside-pressure` | The outside air crushed the {tank}. |
| `valve-failed` | The {part} {stuck / leaked / moved slowly} when it was ordered to {detail}. |
| `sensor-failed` | {Channel} read {value} while the readings beside it gave {expected}. |
| `ground-work/built` with a flaw | A flaw in this unit's {part}, from when it was built. |
| `ground-work/built` without one | This unit's {part} were weaker than most. |
| `ground-work/loaded` | {Value} of {contents} was loaded. |
| `band-left` | {Channel} read {value}. The band ended at {limit}. |

- **`{the control}`** is a phrase that the text pack holds for each control, such as "the oxygen tank's vent". `{shown as}` is the name on the Bench in lower case.
- **A number nobody read is left out with its sentence.** If the skin was found torn but no gauge read the pressure, the sentence ends after "opened".
- **`{limit}` for the unit's own limit** is never used at the Stand but after an inspection measured it, and then the sentence adds: "This one gave way at {limit}."
- **Numbers are rounded** as in the Working wording (interface direction, 2.3).

## 4.7 The Last Good Moment

PRE-M12 defines it and how it is found: the latest moment at which an action that the test itself offered would still have avoided the loss, on the truth, to 0.05 s.

**For a firing the actions are** two: a no-go at the Commit Gate, and **the stop**, which is the Procedure's own ending, run early: the engine off, feed valves shut, gas off, vents open, drains shut. The stop can be ordered at any time after the gate, during the ten seconds of the count too. "Avoided" means that no unit is lost.

**A trace of an outcome under severity 3 has no Last Good Moment,** because nothing was lost.

**Three times stand together** on the test's strip of time and below it (PRE-M12):

| | Words |
|---|---|
| The first sign | The first observation of an event on the shown chain with severity 1 or more, or of a reading outside its band, whichever is earlier |
| **The Last Good Moment** | With the action that would have worked: "Stopping the engine" or "No go at the gate" |
| The last gate | The last Commit Gate at which a no-go would have saved it, with its name and time |

Between the first sign and the Last Good Moment lies the time there was to act. One sentence says what it was worth. A person needs 1.0 s from a sign to an order. A rule in a Procedure needs one step of the simulation and the time for which the rule itself asks a limit to be passed. The travel time of the signal is added both ways. The 1.0 s is Tuned and the simulation team agrees with it. It fits an alarm that is expected and has one planned answer, and it is the same for everybody, because how fast a certain person reacts is hidden truth.

| Time to act | Sentence |
|---|---|
| 1.0 s or more | There were {time} to act in. |
| 0.05 s to 1.0 s | There were {time} to act in. That is too short for a person. A rule in the Procedure could have done it. |
| Less, or the sign came later | Nothing showed in time. No action during the firing could have been expected. |

The 15 ways to break the engine (BEN 5.6) give all three. A steel wall passes its limit some ten seconds before it burns through. A tank runs dry a tenth of a second before the pumps burst. A late igniter shows nothing until the chamber is full.

**Lessons from before the test** stand apart, under "Before the firing" (PRE-M12): each `decision` and `ground-work` on the shown chain, latest first, that would have avoided the loss if it had been at its reference. "With the default of 30 s, the engine would have been whole."

**"Rehearse from here"** stands beside the Last Good Moment from the stage on that brings the Simulator, which is the Seat (GDD 12.3). At the Stand its place is empty. When it comes:

- The replay starts from the copy just before the Last Good Moment, with the revealed causes at their true values and everything else as the agency believes it, and is labeled a rehearsal (PRE-M12, GDD 5.10).
- **The first replay runs without a change.** If it fails like the test, the player makes the one change and runs it again. If it doesn't fail, the chain is incomplete, and the game says so in words: "With everything the trace found, this doesn't happen. Something is still missing."

## 4.8 What each cause was worth

When the test has ended, the shown origins are tried with and without each other, at most the five with the largest shares, in at most 31 runs (PRE-M11). The wording follows PRE-M11's table and stands at the origin:

| Result | Words at the origin |
|---|---|
| Without it, no loss | Without this, it would not have happened. |
| It alone brings the loss | This alone was enough. |
| Both of the above | Without this, it would not have happened, and this alone was enough. |
| The smallest groups that must go together | At least one of these was needed: {origins}. |
| None of these | This contributed. |
| Every origin at reference still brings the loss | This would have happened even as planned. |

The word "probably" is added when PRE-M11 asks for it.

**The reference value** is what an origin is compared with, and it is what `expected` holds in an event of type 44. It has to be one value, or two programs would share out the blame differently:

| Origin | Its reference |
|---|---|
| A value of a plan | Its default in the Procedure, as the version that was run states it |
| A value of a design | Its value in the block the draft came from. For a design that came from none, the family's default |
| A line changed in a Procedure | The Procedure it was copied from |
| An order by hand | No order: the Procedure's own value at that moment |
| A unit's own limit, life or offset | The center of the belief before the test |
| Earlier use | What the plans of those tests said they would use |
| Weather, space, a hit | The forecast, or no hit |
| A choice that was `waiver` or `inquiry-closed` | Not tested. It is listed as a lesson from before the test |

So the plan that ran 70 s on the supplied load has one origin and not two. The load was at its default, so putting it back changes nothing, and its share is 0. If both the load and the duration had been changed, both would stand there.

## 4.9 What the player can do next

An explanation that leads nowhere is a wall. Under every end of a trace stand the ways to go on from exactly there. Each names a place and a value and never a better number, because finding that is the game.

| End | Offered |
|---|---|
| An origin in a design | "Open the draft" at the Bench, with that value selected |
| An origin in a plan or Procedure | "Open the plan", with that value selected, or the line of the Procedure |
| A build | "Order a unit" at another quality level, "Inspect the others": the block's units on hand with the hours it takes |
| Earlier use | "Open the unit": its biography (6.5) |
| Weather | "Open the gate" with the limit that let it pass |
| A gap | "Fit this sensor" to a unit on hand, or into the draft, with its hours and days |
| Any, if there is a Last Good Moment | "Rehearse from here", from the Seat on |
| Any of severity 3 or more | "Close the Inquiry" (5.4) |

## 4.10 Where it stands on the page

The page of a test holds, from top to bottom: its head (1.4), the Call (2.4), the strip of time with its marks, the trace, and the traces of all readings. For a window of 1280 by 720 points at text size 1:

- The chain runs down the left half, latest event at the top. Its head, the outcome, stays in view while the rest scrolls.
- The right half holds the strip of the selected link, large enough to read, and below it who saw it.
- The two lists of a gap and the offers of 4.9 stand in the chain itself, where the question arises.
- Everything the page shows can be read by a program without drawing it: for each link its event, the child it explains, kind, share, observers, sentence, and for each end its kind, both lists and its offers. The checks of [document 7](07-checks-and-open-points.md) read that.

## 4.11 The supplied engine, broken in fifteen ways

The traces below are printed by [our script](checks/check_traces.py) from the tables of this document and the chains of BEN 5.6, with the sensors as supplied and the inspection done. Numbers in braces come from the firing. In the row of many firings the weak unit stands beside the earlier use only if its share is a tenth or more.

<!-- traces: written by checks/check_traces.py -->

| Way | The trace, from the outcome back | Ends at |
|---|---|---|
| Throttle 0.70 | The pressure drop at the injector was too small for a steady flame, and the engine chugged. *(Oxygen at the injector)*<br>The Procedure set the throttle to 0.70. *(the log of orders)*<br>The plan said: throttle 0.70. The default is 1.00. *(the plan)* | procedure |
| 70 s with the supplied load | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The oxygen tank ran dry 11 s before the planned end. *(Level)*<br>The plan said: run for 70 s. The default is 30 s. *(the plan)* | procedure |
| 800 kg of alcohol, 45 s | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The alcohol tank ran dry 6 s before the planned end. *(Level)*<br>The plan said: alcohol loaded 800 kg. The default is 1,200 kg. *(the plan)*<br>The plan said: run for 45 s. The default is 30 s. *(the plan)* | procedure |
| Igniter 0.12 s late | The engine exploded. *(seen from the stand)*<br>The chamber burst on starting. *(Chamber pressure)*<br>The chamber pressure jumped to {value} on starting. The limit is {limit}. *(Chamber pressure)*<br>The Procedure set the igniter to 0.12 s. *(the log of orders)*<br>The plan said: igniter 0.12 s. The default is −0.20 s. *(the plan)* | procedure |
| Oxygen tank at 1.05 bar, and the pump races | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. *(Oxygen pump inlet)*<br>The Procedure set the oxygen tank pressure to 1.05 bar. *(the log of orders)*<br>The plan said: oxygen tank pressure 1.05 bar. The default is 2.4 bar. *(the plan)* | procedure |
| Alcohol gas supply off at ignition | The outside air crushed the alcohol tank. *(seen from the stand)*<br>The pressure in the alcohol tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>The alcohol tank's gas supply was set to off by hand. *(the log of orders)* | command |
| Oxygen feed valve shut after 10 s | The pumps raced and burst. *(Chamber pressure)*<br>The pumps raced to {value}. They are built for {limit}. *(Pump speed)*<br>The line from the oxygen tank ran empty. *(Oxygen pump inlet)*<br>The oxygen tank's feed valve was set to shut by hand. *(the log of orders)* | command |
| Oxygen vent open after 10 s | The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. *(Oxygen pump inlet)*<br>The pressure in the oxygen tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>The oxygen tank's vent was set to open by hand. *(the log of orders)* | command |
| Alcohol drained with vent shut and gas off | The outside air crushed the alcohol tank. *(seen from the stand)*<br>The pressure in the alcohol tank fell to {value}. It should have held {expected}. *(Gas pressure)*<br>The alcohol tank's drain was set to open by hand. *(the log of orders)* | command |
| One engine fired until its bearing fails | A bearing of the pumps wore out. *(Chamber pressure)*<br>The pumps shook at {value}, as a worn bearing does. *(Vibration)*<br>Earlier use: 12 firings of 30 s each. *(Chamber pressure)*<br>This unit's pumps were weaker than most. *(found at the inspection)* | earlier damage, build |
| Holes of 2.5 mm | The chamber rang until its wall burned through. *(Chamber pressure)*<br>The chamber rang at {value}. *(Vibration)*<br>The design says: injector holes 2.5 mm. Block 1 says 5.0 mm. *(the design)* | design |
| A wall of steel | The chamber wall burned through at the throat. *(Chamber pressure)*<br>The throat wall reached {value}. Its limit is {limit}. *(Throat wall)*<br>The design says: wall metal steel. Block 1 says nickel. *(the design)* | design |
| A wall of 1.2 mm | The chamber wall burned through at the throat. *(Chamber pressure)*<br>The coolant pushed the throat wall in. It pressed with {value}, and the wall is rated for {limit}. *(Alcohol pump outlet)*<br>The design says: wall at the throat 1.2 mm. Block 1 says 2.5 mm. *(the design)* | design |
| A bell with area ratio 12 | The nozzle was shaken apart by a jet that had left its wall. *(Chamber pressure)*<br>The nozzle began to shake, as it does when the jet leaves its wall. *(Vibration)*<br>The design says: area ratio 12. Block 1 says 4. *(the design)* | design |
| An alcohol tank with a skin of 1.6 mm, a relief valve at 17 bar, set to 16.5 bar | The alcohol tank exploded. *(seen from the stand)*<br>The skin of the alcohol tank opened. The gas pressed with {value}, and the skin is rated for {limit}. *(found at the inspection)*<br>The design says: relief valve opens at 17 bar. Block 2 says 2.7 bar. *(the design)*<br>The pressure in the alcohol tank rose to {value}. Its limit is {limit}. *(Gas pressure)*<br>The Procedure set the alcohol tank pressure to 16.5 bar. *(the log of orders)* | design, procedure |

<!-- end -->

**What a missing sensor does.** The same script takes off one kind of reading at a time and asks again. Where a row is empty, no single reading that can be left off opens a gap, because another reading, the plan or the wreck shows the same.

<!-- missing: written by checks/check_traces.py -->

| Way | Taken off | What stays above the gap | The first list of the box | The second list |
|---|---|---|---|---|
| 70 s with the supplied load | `pump_speed` | The pumps raced and burst. | Pump speed | The plan said: run for 70 s. The default is 30 s. The oxygen tank ran dry 11 s before the planned end. |
| 800 kg of alcohol, 45 s | `pump_speed` | The pumps raced and burst. | Pump speed | The plan said: alcohol loaded 800 kg. The default is 1,200 kg. The plan said: run for 45 s. The default is 30 s. The alcohol tank ran dry 6 s before the planned end. |
| Oxygen tank at 1.05 bar, and the pump races | `oxygen_inlet` | The pumps raced to {value}. They are built for {limit}. | Oxygen pump inlet | The plan said: oxygen tank pressure 1.05 bar. The default is 2.4 bar. The Procedure set the oxygen tank pressure to 1.05 bar. |
| Oxygen tank at 1.05 bar, and the pump races | `pump_speed` | The pumps raced and burst. | Pump speed | The plan said: oxygen tank pressure 1.05 bar. The default is 2.4 bar. The Procedure set the oxygen tank pressure to 1.05 bar. The pressure at the inlet of the oxygen pump fell to {value}. The pump needs {limit}. |
| Oxygen feed valve shut after 10 s | `pump_speed` | The pumps raced and burst. | Pump speed | The oxygen tank's feed valve was set to shut by hand. The line from the oxygen tank ran empty. |
| One engine fired until its bearing fails | `vibration` | A bearing of the pumps wore out. | Vibration | Earlier use: 12 firings of 30 s each. This unit's pumps were weaker than most. |
| A wall of steel | `throat_wall_temp` | The chamber wall burned through at the throat. | Throat wall | The design says: wall metal steel. Block 1 says nickel. |
| A bell with area ratio 12 | `vibration` | The nozzle was shaken apart by a jet that had left its wall. | Vibration | The design says: area ratio 12. Block 1 says 4. |

No single reading opens a gap in: throttle 0.70; igniter 0.12 s late; alcohol gas supply off at ignition; oxygen vent open after 10 s; alcohol drained with vent shut and gas off; holes of 2.5 mm; a wall of 1.2 mm; an alcohol tank with a skin of 1.6 mm, a relief valve at 17 bar, set to 16.5 bar.

<!-- end -->
