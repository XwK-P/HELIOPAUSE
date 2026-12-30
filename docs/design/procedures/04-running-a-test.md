# 4. Running a test

From the starting Commit to the panel that shows the result. Everything here is a rule of the core, so it holds without a screen too. What the Console draws of it is in [document 5](05-the-console.md).

## 4.1 The states of a test

| State | Begins | What happens | Shown in the steps panel |
|---|---|---|---|
| **No test** | | The crew works, or the stand is free | "No test is running." |
| **Getting ready** | With the starting Commit | The booked jobs (BEN 5.7) | The job that runs and when the count ends |
| **Running** | When the last job is done, with the run's first statement | The run gives its orders | The steps of the text, the one that runs in a bracket |
| **Run over** | With the run's last statement | Nothing by itself. The core waits until the test has ended (REC 1.2) | "The Procedure has ended." |
| **Ended** | With the event `test-ended` | The panel of the result appears (REC 1.2) | It gives its place to that panel (5.2) |

**The steps panel** shows the names of all steps in the order of the text, each done, running or to come. Under the running one stands what it waits for, made from the wait itself:

| The run waits at | Shown |
|---|---|
| `wait 120 s` | The time left: "46 s" |
| `wait until …` | The sentence of the condition with its live values, and the time left until its bound |
| A gate | "Waiting for your Commit" |

At a `wait duration` it adds the planned stop: "Stops in 14.2 s". While the ending runs, the bracket stands around "When the test is stopped".

## 4.2 What the hand may do, and when

| State | Every other control of stand, tanks and engine | `engine.start` | Stop the test |
|---|---|---|---|
| No test, ended | Refused: "The stand is locked. Start the count to use it." | Refused, the same words | – |
| Getting ready. Also after a stop in this state, until the test has ended | Refused: "The crew is at work on the stand until 6 January, 23:20." | Refused, the same words | While a run is there |
| Running, before the go | **Acts** | Refused: "The engine can't start before the go." | Yes |
| Running, after the go. Also when that run is over | **Acts** | **Acts** | While a run is there |
| The ending runs | **Acts,** but for what the ending has set (4.3) | Refused: "The test is being stopped." | It has nothing left to do |
| After a no go, and when a run is over that had begun and never had a go | **Acts** until the test has ended | Refused: "There was no go for this test." | While a run is there |

- **Refusals come from the core** and hold for a script as for the hand. The control stays in its place, drawn as one that can't act, with these words (interface direction, 4.3).
- **Where there is no run to stop,** the switch of "Stop the test" says so: "Nothing is running."
- **An order of the run itself that is refused** is a fault and stops the run like a rule (technical design 05, section 7). That happens to a text that starts the engine before its gate, or goes on to the start after a no go.
- **Readings live in every state.** So do the gauges that hang on a tank.
- **Between two tests the crew sets every control back to its default,** the power included. That is part of `make_safe`. So no test begins with what a hand left behind in the one before, and the two loads begin at the capacity of their tanks (6.5). What the crew moves leaves no event 32. For the Record the state "a control stands somewhere" (REC 3.6) ends with the test, and in the next one a control without an order stands at its default.
- **While the game is paused,** nothing is sent to the core (technical design 02, section 7). A control that is moved goes back at once and says "Paused" (GDD 5.14). There are two exceptions, and both are sent in the first step after the clock runs again: the answer at a gate (3.5), and acknowledging (4.5), which silences the sounder at once.
- **In a cockpit two switches act before the starting Commit,** the battery and the cabin lights, because without them the person inside sees no panel ([9.1](09-the-cockpit.md#91-one-panel-in-two-materials)). For a stand the table holds as it is.
- **Nothing else is held back.** A player may drain a tank with its vent shut, or start a second time by hand after the run is over. BEN 5.6 lists what comes of it.

## 4.3 Taking a control by hand, and giving it back

**Touching is taking.** Moving a switch or a setting gives the order and takes that one control, in one act and without a question.

| | What happens |
|---|---|
| The control | Carries the mark of the hand until it is given back. A thin second mark on it shows where the run wants it |
| The run | Goes on. What it orders for this control has no effect and is logged as dropped (technical design 05, section 7). The steps panel names the last one: "The Procedure asked for the oxygen vent to shut." |
| Everything else | Stays with the run |

**Giving back** is one action on the mark of the hand, which says so: "By hand. Give it back." The control then goes to where the run last wanted it, also if that order was dropped. If the run never ordered anything there, the control stays where it is.

**The steps panel always says what is in the hand.** One row over "Stop the test" is kept for it, empty while nothing is taken: "By hand: throttle. Give it back", or "By hand: 3 controls. Give all back". So a control that was taken in a bank that is folded now isn't forgotten.

**A hold ends** when the control is given back, when the ending sets the control, or when the test has ended. At the end of the test the control stays where it is, until the crew sets it back (4.2). Until then giving back also works after the run is over.

**A verb is an act and not a place.** `engine.start` and `engine.shutdown` have no state that a hand could hold. So:

- Pressing one takes nothing. The run's later order for the same verb acts as well. Keeping a verb for oneself, such as the cutoff of a burn, comes with the Seat.
- A lifted guard doesn't hold it either. **A rule or an ending can stop the engine at any moment, also while the player's hand is on Stop with the guard up.** Otherwise the most careful player would switch off the one rule that protects the engine.
- The order isn't made up later. What passed has passed.
- **A verb that finds nothing to do has no effect:** Start while the engine isn't off, Stop while it is off or already shutting down. So the order that began the shutdown is the parent of `engine-stopped`, and no later one.

**The ending takes over.** It writes above the hand, so every control it sets is taken back from the hand and its mark goes, also if the control stands there already. A hand on a control that the ending has set is refused until the ending is over: "The ending has this control for 3 s more."

**On record:** each order by hand that moves a control or takes it is an event 32 `by-hand`, so one that takes a control where it stands is one too. From then on the hand is why it stands there. The first one sets the flag "flown by hand" in the row of the test. Answering a gate, moving the Call and stopping the test don't. An order of the run that was dropped has no event and stands in the recording. Giving back is an order by hand too, if it moves the control.

Leaving the Console for another place gives nothing back and changes nothing. Axes, the Copilot and leaving a vehicle come with the Seat.

## 4.4 Stopping the test

**"Stop the test"** is one guarded control at a fixed place in the steps panel. It sends the command `AbortRun`, and the `on abort` block runs.

| When | What it does | What it costs |
|---|---|---|
| Getting ready | No statement of the run is ever carried out | The jobs of this test that are done or have begun. While the crew still works on the last firing that is nothing. `make_safe` isn't needed, because nothing was loaded |
| Running, before the start of the engine | The ending. Liquid stays in the tanks | The three jobs before the fire, then `make_safe`. There is nothing to read, inspect or refit |
| After the start | The ending: the engine stops first | What was planned |
| The ending runs already | Nothing | |

- **It isn't the engine's own Stop.** That one shuts the engine down and leaves the rest to the text, which goes on to its end. Both are always there. They have different places, shapes and words: "Stop the engine" in the bank of the engine, "Stop the test" with the steps.
- **A text without `on abort`** has a control with other words: "Stop the run. Controls stay as they are."
- **A no go costs the same** as a stop before the start.
- **One thing stops a test that is being got ready without the player:** the inspection of the last firing finds that a unit of the new test is lost, though no instrument had shown it (REC 4.2). The test ends at that moment, with the result 4 (3.8) and at no cost. Nothing of it has begun, and the loss belongs to the last firing, so there is nothing to wait for (REC 1.2). The panel of the result names it, and elsewhere an alert says it (4.7): "Engine 7 can't be fired. The inspection found its pumps broken." Any other finding stops nothing. It stands before the player until the go (3.4).
- **On record** it is an event 34 `by-hand`, and the orders of the ending are events 32 `by-procedure` with that event as their parent (REC 3.5). An end by the inspection is an event 34 `by-rule`, with `inspect` as its `detail` and what the inspection reported as its parent (REC 3.5).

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
6. **It measures against what a sound machine would do with these controls,** and not against the predicted trace. The trace holds whatever the plan itself does wrong: with the plan of 70 s the tanks are dry after 59 s in the trace too. A limit that followed it would stay dark just when it is needed.

**The words of 4.6:**

| Word | Means |
|---|---|
| **Burning** | From the end of the start until the order to stop, as in REC 3.4. The start has ended when the chamber has reached 90% of the pressure asked for, and after 3 s at the latest |
| **Steady** | From 3 s after the start command, or after the last order to the throttle, until the order to stop, as in BEN 5.5. A second that is looked at lies wholly in it |
| **Asked for** | The throttle as it stands now, times the rated chamber pressure |
| **The order to stop** | It counts from the moment it is given, by the text, a rule or the hand, also if the engine is off by then or the power is gone |
| **Ordered,** for a valve | The last order for it that acted, by the run or the hand. One that was dropped or found no power doesn't count |
| **Planned,** for the gas in a tank | While the run wants the vent open: the outside air's pressure, from that order on. The last order counts, also one of the ending, of a no go, or one that the hand made the run drop. While the run wants the vent shut: the predicted trace. Before the go no trace runs, so with the vent wanted shut there is no planned pressure and no caution |

**The predicted trace** is the run at the mean, in which nothing breaks (PRE-M4). It runs from the go to ten seconds after the last order of the text, and after that its last value holds. Its time counts from the last thing the run waited for, the go included, as in PRE-M8. The caution takes it as it was drawn at the go. What is learned in flight narrows the band that is drawn and moves no caution.

**Lit until seen.** An annunciator goes dark when its reading has been back inside for 1 s *and* the player has acknowledged it.

- **Until it has gone dark it is the same one.** A reading that flickers about its limit makes one stroke and not twenty. The next crossing after that is new.
- **A warning over a caution is always new,** also if the caution was acknowledged. When an acknowledged warning is back between the two limits, the caution stays lit.
- **A limit that no longer applies** counts as back inside.
- **A reading without a valid value** is neither past its limit nor back inside. What was lit stays as it was, a warning as a warning, until the reading is valid again or the test has ended.
- **Acknowledging** is one action for all of them. Its target is the annunciators themselves. It counts for those that had lit when the player saw them, so one that lights at the same moment isn't silenced unseen. An acknowledged one that is still past its limit stays lit and is silent.

**A rule that trips** lights an annunciator as a warning, with the words of the rule: "Chamber pressure too high". It is that of the comparison whose change made the rule trip: the last one that turned false, or that turned true under a `not`. Of several at one grid time the first in the text counts. A rule that gives up for want of a reading (4.8) lights it in the same way. For the annunciator the limit of the rule goes on applying until the test has ended, although the ending disarms the rule. If the reading has no annunciator, the words stand in the steps panel alone, as they do in any case.

## 4.6 The limits at the Stand

First figures, except those that are lines of the Margin Sheet or of technical documents. "–" in the last column means: always.

| Reading | On its annunciator | Caution | Warning | When |
|---|---|---|---|---|
| `{tank}.gas_pressure` | Oxygen gas, Alcohol gas | Under 0.9 of planned for 1 s, or over the relief pressure | 0.05 bar or more under the outside air, or over what the skin is rated for | – |
| `{tank}.level` | Oxygen level, Alcohol level | – | Less than 0.01 above what can't be drawn (BEN 5.2) | from the start command until the order to stop |
| `{tank}.vent_position` | Oxygen vent, Alcohol vent | More than 0.05 from where it was ordered, 1 s after the order | – | – |
| `{tank}.shell_strain`, if fitted | Oxygen skin, Alcohol skin | – | Over the strain at the rated load | – |
| `engine.oxygen_inlet`, `engine.fuel_inlet` | Oxygen inlet, Alcohol inlet | Under what the pump needs at its speed: *v* + (*n* − *v*) × (`pump_speed` over rated)². *n* is the figure `oxygen_inlet_needed` or `fuel_inlet_needed` of the design, *v* the vapor pressure of BEN 3.5, 1.013 bar for oxygen and 0.056 bar for alcohol. Without a reading of the speed: under *n* | – | burning |
| `engine.oxygen_valve`, `engine.fuel_valve`, `engine.turbine_valve` | Oxygen valve, Alcohol valve, Turbine valve | More than 0.05 from where the engine's controller has ordered it, for 1 s | – | – |
| `engine.pump_speed` | Pump speed | – | Over the limit of `pump-speed` | – |
| `engine.peroxide_level` | Peroxide | 0.02 or less | – | burning |
| `engine.turbine_temp` | Turbine inlet | Over 1.1 times rated (document 02) | – | – |
| `engine.chamber_pc` | Chamber | Highest over lowest of the last second by more than a tenth | Over the limit of `chamber-pressure`. Or under half of the pressure asked for, from 1 s after the start command or an order to the throttle until the order to stop | the caution while steady |
| `engine.throat_wall_temp` | Throat wall | – | Over the limit of `throat-wall` | – |
| `engine.coolant_temp` | Coolant | Over the figure `coolant_boiling` of the design | – | – |
| `engine.vibration` | Vibration | Over 1.5 times that of a sound engine, which is 10 g times the throttle, or times `chamber_pc` over rated if that is more (PRP-M11) | Over 5 times that | the caution while burning, the warning from the start command until 4 s after the order to stop |
| `stand.thrust` | Thrust | Over what the stand holds | – | – |
| `stand.deluge_flow` | Water | Under half of what the stand gives | – | burning |
| Any reading that is always on the Console | its own | No valid value for 1 s: "no reading", or "no power" | – | – |

- **For a supplied firing no annunciator lights.** Every start passes near two limits, and neither is reached (BEN 5.5).
- **Other readings have none:** no limit is known for them, or another reading shows the same sooner. Nobody measures `burnout`, `wall-strength`, `tone` and `cycles` directly. Their lines are past their limit on the Margin Sheet, and what comes of it lights the vibration, the throat wall or the chamber pressure.
- **The same figures as the Record.** Where REC 4.4 has a reading that shows an event, the threshold is the same here. So what lit during the test is what the Why trace names. Where REC says "planned" for the chamber pressure and the vibration, 6.5 asks it for the measures of this table, and for the formula of the two inlets.
- **The proposal of BEN 6.3,** all lines of "Loads and wear" and "Heat" that a reading shows, is followed. `wear` shows as vibration.

## 4.7 Alerts and the clock

An alert says that something needs the player (GDD 5.14). Until the Watch Bill comes with Orbit and return ([12.8](12-far-from-the-desk.md#128-the-watch-bill)), the list is fixed:

| Alert | When | What it does to the clock |
|---|---|---|
| A gate waits for an answer | It opens | Back to 1x, and stopped if it ran at more than 10x |
| A warning | It lights | Back to 1x until it is acknowledged |
| A caution | It lights | At most 100x until it is acknowledged |
| A test has ended | `test-ended`, or the loss, if there was one | After a loss it holds (REC 1.2) |
| The run gave up and the text has no ending (technical design 05, section 7) | It ends. Every control stays where it is | Back to 1x |
| The inspection found something that concerns a test that is being got ready (3.4), or ended that test (4.4) | The job is done | Back to 1x, and stopped if it ran at more than 10x |
| The stand is free again and no test waits for it, a unit is finished that no open entry of the Manifest has, the inspection found something else | The job is done | Stopped, if Run Ahead was on. Otherwise none |
| A vehicle is ready on its pad, from the Seat on | The last job before the count is done | Stopped, if Run Ahead was on. Otherwise none |

- **At the place where it happens** the instruments speak, and the frame shows no line for it. Elsewhere it is a line with "Go there" (interface direction, 6.1).
- **The clock never goes up by itself.** What lowered it is named beside it.
- **The core says what is lit,** and the driver holds the clock by it (technical design 02, section 7). So a headless run meets the same clock as a player.

## 4.8 When a reading is gone

- **A comparison with an invalid reading** is unknown and does nothing for 2 s, unless the condition is settled without it. Then the run gives up and the ending runs (technical design 05, section 6). At the Stand that concerns the chamber pressure all the time, and the levels while the run waits for them.
- **A figure on the Console** keeps the last valid number for 0.5 s, marked as old, and then says "no reading" (first figure).
- **Two sensors that disagree** give no valid reading. What a channel with several sensors reads is FLR-M12. So one that jumps stops the supplied firing 2 s later, with the words "No valid reading of the chamber pressure" and never as an overpressure. A player who would rather trust one sensor can write so (2.6).
- **A reading is lost with its sensors,** and not because a part has failed. An explosion takes every sensor of the units that it destroys. Any other failure leaves them, such as burst pumps, a wall that burned through or a broken nozzle. Then `chamber_pc` reads that the pressure is gone, and the one rule, which watches for too much, does nothing. A part that was destroyed keeps its channels until it is taken off the stand, without valid readings, so the same 2 s apply.
- **Without power** no reading and no control works, except the switch of the power itself, and no order of a run acts, that of the ending included. The engine stops by itself: springs shut its valves, with the times of an ordinary stop, and it stays off when the power is back (BEN 3.8). The valves of the tanks and of the stand stay where they were. The gauges on the tanks go on.

## 4.9 What is said on the loop

At the Stand the loop has one speaker, TEST CONDUCTOR. Those of a flight are in [10.1](10-the-loop-and-the-checks.md#101-the-positions). The lines are templates with captions (GDD 9.6). Nothing is said that no instrument has shown.

| When | Line |
|---|---|
| A `note` of a supplied text | Its words: "All personnel stand clear.", "Recorders on.", "Draining both tanks." |
| The go gate has been open for 1 s | One line for each row: "Oxygen level is go." or "Nitrogen bottles are no go." Then "Waiting for your go." It is one call, said in turn |
| The player's answer | "We are go.", "No go.", or for an override "Going past the limit." |
| The last 3 s before a `do engine.start`, if only timed waits stand before it | "Three. Two. One." |
| After a start command, `chamber_pc` reads over half of the pressure asked for (4.5) for the first time | "Ignition." |
| It then reads 90% of it for the first time | "Mainstage." |
| The first order to stop after a start: by the text, by hand, or by "Stop the test" | "Shutdown.", if the engine was running |
| A rule trips, or the run gives up for another fault | "Stop, stop, stop." and the words of the rule or of the fault. No "Shutdown." after it |
| 4 s after it was observed that the engine stopped or was lost (events `engine-stopped` and `exploded`, REC 4.4), unless it runs again | "Shutdown at 30 seconds." With the engine lost (severity 3 or more, REC 3.3): "The engine is gone." Then "All channels recorded. Good test." |
| 4 s after it was observed that the engine did not light | "The engine did not light. All channels recorded." |

- **The seconds** are those of the order that stopped the engine, counted from the start command and rounded. If none did, they are those at which the stop was observed.
- **"Good test." is said of a loss too.** It means that the test gave its data, and nothing else (GDD 9.2). If the power was off at any time since the start, both "All channels recorded." and "Good test." are left out. And "Good test." is never said when somebody was hurt or has died.
- **A gate with more than six rows** is called in at most six lines: the rows that read no go, at most five of them in the order of the text, and then "All other limits are go." or, if there are more, "3 more are no go."
- **Each line is said once for a start.** When the text comes to its own order to stop after the player has stopped the engine, nothing is said.
- **Cautions and warnings are not spoken** at the Stand. They have their own sounds (6.5).
- **A `note` in a text the player wrote** is captioned as typed, with "from your Procedure" as its speaker. It is never spoken by a voice.
- **The whole loop can be set to captions only,** like every callout.

## 4.10 What goes on record

"The line" is a name of the kind `line`, `step` or `gate` with its number (1.7).

| What | Event (REC 3.4) | `detail` |
|---|---|---|
| An answer at a gate | 33, by [3.8](03-commit-gates.md#38-what-goes-on-record) | the gate |
| A step begins | 35 `began` | the step |
| An order of the run or of the ending that changes something | 32 `by-procedure` | the line |
| An order by hand that moves a control or takes it into the hand, also by giving a control back | 32 `by-hand` | the Console |
| A rule trips | 42 `past-rule` with the reading and the limit of the comparison that made it trip (4.5), then 34 `by-rule` with the 42 as its parent | the line of the rule |
| A reading was invalid for 2 s | The same, with `value` empty | the line that read it |
| `abort` in the text, or any other fault of the run | 34 `by-rule` | the line |
| A `stop` in the text | None of its own. The row of the test holds the result (3.8) | |
| The player stops the test | 34 `by-hand` | the Console |
| The inspection of the last firing finds a unit of this test lost (4.4) | 34 `by-rule`, with the 43 of the finding as its parent | the job `inspect` |
| The test has ended | 35 `test-ended` | |

- **An order of the run for a control that already stands there** leaves nothing, and neither does a verb that finds nothing to do (4.3). The start command, from which a test counts its times, is the first one that acted.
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

## 4.12 What is sent to the core

Everything a player does to a test is one of these commands. A script sends the same ones. Whatever isn't in the table, such as the layout of the Console, the wording of an instrument or a look at a gauge, stays outside the core.

| Command | Carries | Has effect |
|---|---|---|
| `Commit` that starts | The stand, the article with its units, the text (its id and version, or the lines of a new one), a value for each `given` line, the hash of the prediction that was shown, and the Call if the text has no gate | If no reason of 3.2 stands against it |
| `Commit` at a gate | The gate, the mark `past` (3.5), the hash of the prediction that was shown, trace and band (technical design 04, section 3), and the Call: its quantity, its value and whether the player moved it | While that gate is open |
| `NoGo` | The gate | While that gate is open |
| `AbortRun` | The run | While that run is there |
| An order | The channel, and for a switch the state, for a setting the value. It takes the channel into the hand, but not a verb | As 4.2 says |
| `ReturnChannel` | The channel, or all | While it is in the hand |
| `Acknowledge` | The time of the picture that the player saw | Always |

- **Keeping a result and going back** are commands of the Record (REC 1.2).
- **`TakeChannel` alone,** without an order, is for verbs and comes with the Seat.
- **Moving the Call sends nothing.** It is kept beside the plan like a draft, and the `Commit` carries it.
- **A refused command** has no effect and gives back its reason as a name, for which the text pack has the words.
