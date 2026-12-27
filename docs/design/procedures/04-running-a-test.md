# 4. Running a test

From the starting Commit to the panel that shows the result. Everything here is a rule of the core, so it holds without a screen too. What the Console draws of it is in [document 5](05-the-console.md).

## 4.1 The states of a test

| State | Begins | What happens | Shown in the steps panel |
|---|---|---|---|
| **No test** | | The crew works, or the stand is free | "No test is running." |
| **Getting ready** | With the starting Commit | The booked jobs (BEN 5.7) | The job that runs and when the count ends |
| **Running** | When the last job is done | The run gives its orders | The steps of the text, the one that runs in a bracket |
| **Run over** | With the run's last order | Nothing by itself. The core waits until the test has ended (REC 1.2) | "The Procedure has ended." |
| **Ended** | With the event `test-ended` | The panel of the result appears (REC 1.2) | The same |

**The steps panel** shows the names of all steps in the order of the text, each done, running or to come. Under the running one stands what it waits for, made from the wait itself:

| The run waits at | Shown |
|---|---|
| `wait 120 s` | The time left: "46 s" |
| `wait until …` | The sentence of the condition with its live values, and the time left until its bound |
| A gate | "Waiting for your Commit" |

At a `wait duration` it adds the planned stop: "Stops in 14.2 s". While the ending runs, the bracket stands around "When the test is stopped".

## 4.2 What the hand may do, and when

| State | Every control of stand, tanks and engine | `engine.start` | Stop the test |
|---|---|---|---|
| No test, ended | Refused: "The stand is locked. Start the count to use it." | Refused | – |
| Getting ready | Refused: "The crew is at work on the stand until 4 January, 14:10." | Refused | Yes |
| Running, before the go | **Acts** | Refused: "The engine can't start before the go." | Yes |
| Running, after the go, and run over | **Acts** | **Acts** | While a run is there |
| After a no go | **Acts** until the test has ended | Refused: "The answer was no go." | While a run is there |

- **Refusals come from the core** and hold for a script as for the hand. The control stays in its place, drawn as one that can't act, with these words (interface direction, 4.3).
- **Readings live in every state.** So do the gauges that hang on a tank.
- **While the game is paused,** a control that is moved goes back at once and says "Paused" (GDD 5.14). The one exception is the answer at a gate (3.5).
- **Nothing else is held back.** A player may drain a tank with its vent shut, or start a second time by hand after the run is over. BEN 5.6 lists what comes of it.

## 4.3 Taking a control by hand, and giving it back

**Touching is taking.** Moving a switch or a setting gives the order and takes that one control, in one act and without a question.

| | What happens |
|---|---|
| The control | Carries the words "by hand" until it is given back. A thin second mark on it shows where the run wants it |
| The run | Goes on. What it orders for this control has no effect and is logged as dropped (technical design 05, section 7). The steps panel names the last one: "The Procedure asked for the oxygen vent to shut." |
| Everything else | Stays with the run |

**Giving back** is one action beside the words "by hand". One more, "Give everything back", stands in the steps panel whenever at least one control is taken. The control then goes to where the run last wanted it, also if that order was dropped. If the run never ordered anything there, the control stays where it is.

**A verb is an act and not a place.** `engine.start` and `engine.shutdown` have no state that a hand could hold. So:

- Pressing one takes nothing. The run's later order for the same verb acts as well. Keeping a verb for oneself, such as the cutoff of a burn, comes with the Seat.
- A lifted guard doesn't hold it either. **A rule or an ending can stop the engine at any moment, also while the player's hand is on Stop with the guard up.** Otherwise the most careful player would switch off the one rule that protects the engine.
- The order isn't made up later. What passed has passed.

**The ending takes over.** It writes above the hand, so every control it moves is taken back from the hand, and the words "by hand" go. A hand on a control that the ending has moved is refused until the ending is over: "The ending has this control for 3 s more."

**On record:** each order by hand is an event 32 `by-hand`. The first one sets the flag "flown by hand" in the row of the test. Answering a gate, moving the Call and stopping the test don't. A dropped order has no event, because nothing happened. It stands in the recording.

Leaving the Console for another place gives nothing back and changes nothing. Axes, the Copilot and leaving a vehicle come with the Seat.

## 4.4 Stopping the test

**"Stop the test"** is one guarded control at a fixed place in the steps panel. It sends the command `AbortRun`, and the `on abort` block runs.

| When | What it does | What it costs |
|---|---|---|
| Getting ready | No statement of the run is ever carried out | The jobs that are done or have begun. `make_safe` isn't needed, because nothing was loaded |
| Running, before the start of the engine | The ending. Liquid stays in the tanks | The three jobs before the fire, then `make_safe`. There is nothing to read, inspect or refit |
| After the start | The ending: the engine stops first | What was planned |
| The ending runs already | Nothing | |

- **It isn't the engine's own Stop.** That one shuts the engine down and leaves the rest to the text, which goes on to its end. Both are always there. They have different places, shapes and words: "Stop the engine" in the bank of the engine, "Stop the test" with the steps.
- **A text without `on abort`** has a control with other words: "Stop the run. Every control stays where it is."
- **A no go costs the same** as a stop before the start.
- **On record** it is an event 34 `by-hand`, and the orders of the ending are events 32 `by-procedure` with that event as their parent (REC 3.5).

## 4.5 Caution and warning

An instrument has two levels that speak up:

| Level | Means | Shown and heard (interface direction, 6.1) |
|---|---|---|
| **Caution** | A reading is past a limit, or a reading that must be there is gone | Its annunciator lit as an outlined box, one stroke |
| **Warning** | Past this limit something can be lost before a person has understood why | Its annunciator lit as a filled box, the sounder until it is acknowledged |

**So the warning is a level of its own.** The interface and the audio direction proposed it, and 30 s from the limit to the loss is the measure (first figure): a throat wall over its limit burns through in some ten seconds, and a chugging engine shakes to the end of its run.

Rules for both, now and later:

1. **An annunciator is named after its reading** and never after a cause: "Throat wall", not "Overheating". What the cause is, the Why trace finds.
2. **It reports and never predicts.** The Line shows what is coming. An annunciator lights when a reading is past its limit now.
3. **It stops nothing.** Only the text and the hand do.
4. **It reads what the Console reads,** noise and faults included, and never the truth. So a sensor can light it wrongly, and a caution can miss what no sensor measures.
5. **It is worked out in the core,** by the schema of the family or work, because most limits need a calculation. A mod's family gets it with the schema.

**Lit until seen.** It stays lit until its reading has been back inside for 1 s *and* the player has acknowledged it. One action acknowledges all that are lit. An acknowledged one that is still past its limit stays lit and is silent. If it comes back inside and passes the limit again, it is new.

**A rule that trips** lights the annunciator of its reading as a warning, with the words of the rule: "Chamber pressure too high".

**"Planned"** is what the predicted trace has for this moment. The trace runs from the go to the end of the text. Before the go, a tank with its vent open is planned to stand at the outside air's pressure, and its level to rise with the stand's filling flow.

## 4.6 The limits at the Stand

First figures, except those that are lines of the Margin Sheet or of technical documents. "While burning" is between the end of the start and the order to stop, as in REC 3.4.

| Reading | Caution | Warning | When |
|---|---|---|---|
| `{tank}.gas_pressure` | Under 0.9 of planned, or over the relief pressure | 0.05 bar or more under the outside air, or over what the skin is rated for | always |
| `{tank}.level` | – | Less than 0.01 above what can't be drawn | from the start of the engine until the order to stop |
| `{tank}.vent_position` | More than 0.05 from where it was ordered, 1 s after the order | – | always |
| `{tank}.shell_strain`, if fitted | – | Over the strain at the rated load | always |
| `engine.oxygen_inlet`, `engine.fuel_inlet` | Under what the pump needs at this speed (PRP-M8) | – | while burning |
| `engine.oxygen_valve`, `engine.fuel_valve`, `engine.turbine_valve` | More than 0.05 from where the sequence of PRP-M7 has it, for 1 s | – | always |
| `engine.pump_speed` | – | Over the limit of `pump-speed` | always |
| `engine.peroxide_level` | 0.02 or less | – | while burning |
| `engine.turbine_temp` | Over 1.1 times rated (document 02) | – | always |
| `engine.chamber_pc` | Highest over lowest of the last second by more than a tenth | Over the limit of `chamber-pressure`. Or under half of planned, from 1 s after the start until the order to stop | the caution while burning |
| `engine.throat_wall_temp` | – | Over the limit of `throat-wall` | always |
| `engine.coolant_temp` | Over the boiling point | – | always |
| `engine.vibration` | Over 1.5 times planned | Over 5 times planned | the caution while burning |
| `stand.thrust` | Over what the stand holds | – | always |
| `stand.deluge_flow` | Under half of planned | – | while burning |
| Any reading that is always on the Console | No valid value for 1 s: "no reading" | – | always |

- **For a supplied firing no annunciator lights.** Every start passes near two limits, and neither is reached (BEN 5.5).
- **Other readings have none:** no limit is known for them, or another reading shows the same sooner. Nobody measures `burnout`, `wall-strength`, `tone` and `cycles` directly. Their lines are past their limit on the Margin Sheet, and what comes of it lights the vibration, the throat wall or the chamber pressure.
- **The same figures as the Record.** Where REC 4.4 has a reading that shows an event, the threshold is the same here. So what lit during the test is what the Why trace names.
- **The proposal of BEN 6.3,** all lines of "Loads and wear" and "Heat" that a reading shows, is followed. `wear` shows as vibration.

## 4.7 Alerts and the clock

An alert says that something needs the player (GDD 5.14). Until the Watch Bill comes with Orbit and return, the list is fixed:

| Alert | When | What it does to the clock |
|---|---|---|
| A gate waits for an answer | It opens | Back to 1x, and stopped if it ran at more than 10x |
| A warning | It lights | Back to 1x until it is acknowledged |
| A caution | It lights | At most 100x until it is acknowledged |
| A test has ended | `test-ended`, or the loss, if there was one | After a loss it holds (REC 1.2) |
| The stand is free again, a unit is finished, an inspection found something | The job is done | Stopped, if Run Ahead was on. Otherwise none |

- **At the place where it happens** the instruments speak, and the frame shows no line for it. Elsewhere it is a line with "Go there" (interface direction, 6.1).
- **The clock never goes up by itself.** What lowered it is named beside it.

## 4.8 When a reading is gone

- **A comparison with an invalid reading** is unknown and does nothing for 2 s. Then the run gives up and the ending runs (technical design 05, section 6). At the Stand that concerns the chamber pressure all the time, and the levels while the run waits for them.
- **A figure on the Console** keeps the last valid number for 0.5 s, marked as old, and then says "no reading" (first figure).
- **Two sensors that disagree** give no valid reading, by FLR-M12. So one that jumps stops the supplied firing 2 s later, with the words "No valid reading of the chamber pressure" and never as an overpressure. A player who would rather trust one sensor can write so (2.6).
- **Without power** no reading and no control works, except the switch of the power itself, and no order of a run acts, that of the ending included. The engine stops by itself: springs shut its valves, with the times of an ordinary stop, and it stays off when the power is back (BEN 3.8). The valves of the tanks and of the stand stay where they were. The gauges on the tanks go on.

## 4.9 What is said on the loop

At the Stand the loop has one speaker, TEST CONDUCTOR. The lines are templates with captions (GDD 9.6). Nothing is said that no instrument has shown.

| When | Line |
|---|---|
| A `note` of a supplied text | Its words: "All personnel stand clear.", "Recorders on.", "Draining both tanks." |
| The go gate has been open for 1 s | One line for each row: "Oxygen level is go." or "Nitrogen bottles are no go." Then "Waiting for your go." |
| The player's answer | "We are go.", "No go.", or for an override "Going past the limit." |
| The last 3 s before a `do engine.start`, if only timed waits stand before it | "Three. Two. One." |
| `chamber_pc` reads over half of planned for the first time | "Ignition." |
| It reads 90% | "Mainstage." |
| The order to stop, by the text or by hand | "Shutdown." |
| A rule trips | "Stop, stop, stop." and the words of the rule |
| 3 s after the last flow | "Shutdown at 30 seconds. All channels recorded." And "Good test.", if the run reached its end and nothing of severity 1 or more was observed |

- **Cautions and warnings are not spoken.** They have their own sounds.
- **A `note` in a text the player wrote** is captioned as typed, with "from your Procedure" as its speaker. It is never spoken by a voice.
- **The whole loop can be set to captions only,** like every callout.

## 4.10 What goes on record

| What | Event (REC 3.4) | `detail` |
|---|---|---|
| An answer at a gate | 33, by [3.8](03-commit-gates.md#38-what-goes-on-record) | the gate |
| A step begins | 35 `began` | the step |
| An order of the run or of the ending that changes something | 32 `by-procedure` | the line |
| An order by hand that changes something | 32 `by-hand` | the Console |
| A rule trips | 42 `past-rule` with the reading and the rule's limit, then 34 `by-rule` with the 42 as its parent | the line of the rule |
| A reading was invalid for 2 s | The same, with `value` empty | the line that read it |
| `abort` in the text | 34 `by-rule` | the line |
| The player stops the test | 34 `by-hand` | the Console |
| The test has ended | 35 `test-ended` | |

- **An order for a control that already stands there** leaves nothing.
- **A caution leaves no event.** The event is the limit that was passed, if one was, and the recording holds what the instruments read.
- **`command/by-rule`** is for a rule that gives an order without ending the run. The Stand has none.

## 4.11 Names that other documents asked for

| Question | Answer |
|---|---|
| How a waiver names a line of the Margin Sheet | By its id with its part, as BEN 5.5 writes it: `engine.throat-wall`, `oxygen.relief`, `thrust-on-stand`. A line of a gate or rule: the id of the Procedure, the version and the number (1.7) |
| One name for the temperature of the wall | The reading is `throat_wall_temp`, shown as "Throat wall". The line is `throat-wall`. No other name is used |
| Which values of the plan are conditions of an Envelope | `throttle`, `mixture_trim`, `duration` and both tank pressures. They count through what was reached, the six conditions of REC 6.6: thrust lowest and highest, mixture, run time and both inlet pressures |
| Which are not | Both loads, because a firing that ends before the tanks do is the same firing with more or less in them. A load too small ends the run early and shows there. And `igniter_delay`, because no condition of PRE-M9 stands for it. What a late igniter does shows on the line `chamber-pressure`, and a run whose worst case is past a line doesn't start without the player |
| The Procedure's own ending | `on abort`, run by the command `AbortRun` |
